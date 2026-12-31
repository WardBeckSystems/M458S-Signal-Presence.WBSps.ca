// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The alarms as tallies with no page open (XTM (Ward-Beck XTM console) issue XTM#286): the reader thread on a flow that writes in real time, with a
//! stand-in for the MXL (Media eXchange Layer) service. No GET is made; only the IS-07 tally store is read.

use std::time::{Duration, Instant};
use wbs_plugin::services::{self, FlowInformation};

const RATE: f64 = 48_000.0;
const RING: usize = 96_000;

/// Two flows of two channels: "faulty" (a clipped tone and its inverse) and "silent".
struct Flows(Instant);

impl services::Mxl for Flows {
    fn flow_information(&self, id: &str) -> Option<FlowInformation> {
        Some(FlowInformation { flow_id: id.into(), label: id.into(), domain_id: String::new(), channel_count: 2, sample_rate: 48_000, quantum: 64, buffer_length: RING })
    }
    fn write_head(&self, _id: &str) -> Option<usize> {
        Some((self.0.elapsed().as_secs_f64() * RATE) as usize % RING)
    }
    fn read_planar(&self, id: &str, start: usize, count: usize) -> Vec<Vec<f32>> {
        let tone = |frame: usize| if id == "silent" { 0.0 } else { (1.4 * (std::f64::consts::TAU * ((start + frame) % RING) as f64 / 480.0).sin()).clamp(-1.0, 1.0) as f32 };
        vec![(0..count).map(tone).collect(), (0..count).map(|frame| -tone(frame)).collect()]
    }
}

fn wait_for(path: &str, value: bool) {
    let end = Instant::now() + Duration::from_secs(20);
    while wbs_tally::value(path) != Some(serde_json::json!(value)) {
        assert!(Instant::now() < end, "{path} did not become {value}: {:?}", wbs_tally::value(path));
        std::thread::sleep(Duration::from_millis(50));
    }
}

fn post(body: serde_json::Value) {
    wbs_signal_presence::post(body.as_object().unwrap()).unwrap();
}

#[test]
fn each_condition_becomes_a_tally() {
    services::provide_mxl(Box::new(Flows(Instant::now())));
    post(serde_json::json!({"n": 1, "flow": "faulty", "phase_hold_seconds": 0.5, "short_term_on": true, "loudness_hold_seconds": 0.5}));
    post(serde_json::json!({"n": 2, "flow": "silent", "hold_s": 1}));
    wbs_signal_presence::start();
    for path in ["signal-presence/1/clip", "signal-presence/1/clip/2", "signal-presence/1/phase", "signal-presence/1/phase/1", "signal-presence/1/loudness", "signal-presence/2"] {
        wait_for(path, true);
    }
    wait_for("signal-presence/1", false);
    // a condition switched off, and a source taken away, clear their tallies
    post(serde_json::json!({"n": 1, "clip_on": false}));
    wait_for("signal-presence/1/clip", false);
    wait_for("signal-presence/1/clip/2", false);
    post(serde_json::json!({"n": 1, "flow": ""}));
    wait_for("signal-presence/1/phase", false);
    wait_for("signal-presence/1/loudness", false);
    post(serde_json::json!({"n": 2, "flow": ""}));
    wait_for("signal-presence/2", false);
}
