// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M458S Signal Presence Indicator: eight dead-air detectors. The XTM shows them as the ANALYZERS ▸ PRESENCE rack.
//!
//! Why: XTM#117 (DSP audit 1.2, 2026|59): a commentary line, a programme return or a transmitter output that goes
//! silent must light a lamp, raise the yellow dot alarm and set a tally another system can act on, after a hold the
//! operator sets. The model number is of the M458 family (Quad Peak Overload Indicator), S for signal (user,
//! 2026-12-13: WBS catalogue numbers, each module its own repo).
//!
//! Each detector watches one MXL flow (any channel, or one) and gives:
//! - its lamp and state on the face (GET /api/signal-presence),
//! - the IS-07 tally `signal-presence/<n>` (true = dead air) in the Tap's tally store (wbs-tally),
//! - the parameter `signal-presence/<n>/dead_air` for LOGIC, IS-12 and the API card (plugin.rs).
//!
//! Files: detector.rs (the settings and the state machine, tested with the Generators' tone), plugin.rs (the host),
//! this file (the shared state, the reader thread, the API and the settings file signal-presence.json).
//!
//! API:
//! - GET  /api/signal-presence: {detectors: [{n, flow, channel, threshold_db, hold_s, return_s, label, state,
//!   dead_air, level_db, silent_s, flow_ok, flow_label, channels}], flows: [{id, label, channels}]}
//! - POST /api/signal-presence: {"n": 1 … 8, "flow"?, "channel"?, "threshold_db"?, "hold_s"?, "return_s"?, "label"?}

pub mod detector;
mod plugin;
pub use plugin::plug;

use detector::{Config, Detector};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

/// Detectors in the rack. Why: eight M458S modules (and two blanks) make a rack of ten.
pub const COUNT: usize = 8;
/// The reader's tick. Why: 50 ms keeps the reads small; the time is counted in samples, so the tick sets no error.
const TICK: Duration = Duration::from_millis(50);
/// Frames in one chunk at 48 kHz (10 ms). Why: the alarm comes at HOLD to the chunk.
const CHUNK_S: f64 = 0.01;
/// A flow whose head has not moved for this long counts as silence by the wall clock. Why: a stopped writer gives no
/// samples to count, and a stopped writer is dead air too.
const STALL: Duration = Duration::from_millis(250);

/// The shared state: the settings and the state of each detector, and whether its flow answers.
struct State {
    cfg: Vec<Config>,
    det: Vec<Detector>,
    flow_ok: Vec<bool>,
}

fn state() -> &'static Mutex<State> {
    static S: OnceLock<Mutex<State>> = OnceLock::new();
    S.get_or_init(|| {
        let cfg = load();
        Mutex::new(State { det: vec![Detector::default(); COUNT], flow_ok: vec![false; COUNT], cfg })
    })
}

/// Locks the state; a poisoned lock still gives it. Why: a panic in one caller must not stop the alarms.
fn lock() -> MutexGuard<'static, State> {
    state().lock().unwrap_or_else(|e| e.into_inner())
}

/// The path of signal-presence.json: beside the Tap log. Why: every Tap setting file is there.
fn save_path() -> std::path::PathBuf {
    wbs_log::log_path().with_file_name("signal-presence.json")
}

/// Reads the eight settings; a missing or bad file gives the defaults. Why: the settings stay after a restart.
fn load() -> Vec<Config> {
    let mut out = vec![Config::default(); COUNT];
    let v: Value = std::fs::read_to_string(save_path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(Value::Null);
    for (c, d) in out.iter_mut().zip(v["detectors"].as_array().into_iter().flatten()) {
        let _ = c.apply(d);
    }
    out
}

/// Writes the eight settings. Why: `load` reads them back; a write error is ignored (the alarms keep running).
fn save(cfg: &[Config]) {
    let v = json!({"detectors": cfg.iter().map(Config::json).collect::<Vec<_>>()});
    let _ = std::fs::write(save_path(), v.to_string());
}

/// The label of detector `i` for the tally and the devices: the user label, else the flow, else "M458S n".
fn name(cfg: &Config, i: usize) -> String {
    if !cfg.label.is_empty() {
        cfg.label.clone()
    } else if !cfg.flow.is_empty() {
        cfg.flow.clone()
    } else {
        format!("M458S {}", i + 1)
    }
}

/// Sets the IS-07 tally of detector `i` (true = dead air). Why: another system acts on dead air through IS-07.
fn tally(cfg: &Config, i: usize, dead: bool) {
    wbs_tally::set(&format!("signal-presence/{}", i + 1), &format!("M458S {} · DEAD AIR · {}", i + 1, name(cfg, i)), "PRESENCE", json!(dead), "signal-presence");
}

/// The level of a linear peak in dBFS, rounded to 0.1 (None at silence). Why: GET; JSON has no −∞.
fn db(p: f32) -> Option<f64> {
    (p > 0.0).then(|| ((20.0 * (p as f64).log10()) * 10.0).round() / 10.0)
}

/// How long the list of flows is kept. Why: see `flows`; a new flow is in the face's list after this time at most.
const FLOWS_KEEP: Duration = Duration::from_secs(5);

/// One flow as GET gives it. Why: the list and a detector's own flow have the same fields.
fn flow_json(f: wbs_plugin::services::FlowInfo) -> Value {
    json!({"id": f.flow_id, "label": f.label, "channels": f.channel_count})
}

/// Gives all flows, read again after `FLOWS_KEEP`.
///
/// Why: the parameter registry reads GET each 2 s for ever (4 times a second while a page or a controller looks), only
/// for the lamps and the settings. The look at the facts of 400 flows each time was 17 % of a core on an idle Tap
/// (Ward-Beck-Audio-Tap#38).
fn flows() -> std::sync::Arc<Vec<Value>> {
    type Kept = Option<(Instant, std::sync::Arc<Vec<Value>>)>;
    static KEPT: Mutex<Kept> = Mutex::new(None);
    let mut k = KEPT.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, v)) = k.as_ref().filter(|(t, _)| t.elapsed() < FLOWS_KEEP) {
        return v.clone();
    }
    let mxl = wbs_plugin::services::mxl();
    let v = std::sync::Arc::new(mxl.flow_ids().into_iter().filter_map(|id| mxl.flow_info(&id)).map(flow_json).collect::<Vec<_>>());
    *k = Some((Instant::now(), v.clone()));
    v
}

/// Gives GET /api/signal-presence. Why: the face draws its lamps and screens from it.
pub fn status() -> Value {
    let flows = flows();
    // A flow that a POST just gave can be newer than the list.
    let newer: Vec<Value> = lock().cfg.iter().map(|c| c.flow.clone()).filter(|id| !id.is_empty() && !flows.iter().any(|f| f["id"] == id.as_str())).filter_map(|id| wbs_plugin::services::mxl().flow_info(&id)).map(flow_json).collect();
    let s = lock();
    let dets: Vec<Value> = (0..COUNT)
        .map(|i| {
            let (c, d) = (&s.cfg[i], &s.det[i]);
            let info = flows.iter().chain(&newer).find(|f| f["id"] == c.flow.as_str());
            let mut v = c.json();
            v["n"] = json!(i + 1);
            v["state"] = json!(if !c.flow.is_empty() && !s.flow_ok[i] && !d.alarm { "no-flow" } else { d.word(c) });
            v["dead_air"] = json!(d.alarm);
            v["level_db"] = json!(db(d.peak));
            v["silent_s"] = json!((d.silent_s * 10.0).round() / 10.0);
            v["flow_ok"] = json!(s.flow_ok[i]);
            v["flow_label"] = info.map_or(Value::Null, |f| f["label"].clone());
            v["channels"] = info.map_or(Value::Null, |f| f["channels"].clone());
            v
        })
        .collect();
    json!({"detectors": dets, "flows": *flows})
}

/// Handles POST /api/signal-presence: one detector's settings. Gives the new GET.
///
/// Why: the face's keys and screens, LOGIC and IS-12 change one setting at a time.
pub fn post(d: &serde_json::Map<String, Value>) -> Result<Value, String> {
    let n = d.get("n").and_then(Value::as_u64).filter(|n| (1..=COUNT as u64).contains(n)).ok_or(format!("n: 1 … {COUNT}"))? as usize;
    {
        let mut s = lock();
        let i = n - 1;
        let before = s.cfg[i].clone();
        s.cfg[i].apply(&Value::Object(d.clone()))?;
        if s.cfg[i].flow != before.flow || s.cfg[i].channel != before.channel {
            // a new source starts from present: its silence counts from now
            let was = s.det[i].alarm;
            s.det[i] = Detector::default();
            s.flow_ok[i] = false;
            if was {
                tally(&s.cfg[i], i, false);
            }
        }
        if s.cfg[i].label != before.label {
            let dead = s.det[i].alarm;
            tally(&s.cfg[i], i, dead);
        }
        save(&s.cfg);
    }
    Ok(status())
}

/// The reader of one detector between ticks: its flow, its last head, when the head last moved.
struct Reader {
    flow: String,
    last: Option<usize>,
    moved: Instant,
    tick: Instant,
}

/// The thread: every 50 ms it reads the new samples of each detector's flow and feeds them in 10 ms chunks.
///
/// Why: an alarm runs whether or not somebody looks (it is not a view, it is the dead-air alarm); a detector with no
/// flow costs nothing.
fn run() {
    let now = Instant::now();
    let mut rd: Vec<Reader> = (0..COUNT).map(|_| Reader { flow: String::new(), last: None, moved: now, tick: now }).collect();
    {
        let s = lock();
        for i in 0..COUNT {
            if !s.cfg[i].flow.is_empty() {
                tally(&s.cfg[i], i, false);
            }
        }
    }
    loop {
        std::thread::sleep(TICK);
        if wbs_common::is_shutting_down() {
            return;
        }
        let mxl = wbs_plugin::services::mxl();
        for (i, r) in rd.iter_mut().enumerate() {
            let cfg = lock().cfg[i].clone();
            let now = Instant::now();
            let wall = now.duration_since(r.tick).as_secs_f64();
            r.tick = now;
            if cfg.flow.is_empty() {
                r.flow.clear();
                r.last = None;
                continue;
            }
            if r.flow != cfg.flow {
                r.flow = cfg.flow.clone();
                r.last = None;
                r.moved = now;
            }
            let (info, head) = (mxl.flow_info(&cfg.flow), mxl.write_head(&cfg.flow));
            let mut planar = None;
            let ok = match (&info, head) {
                (Some(f), Some(h)) if f.buffer_length > 0 => {
                    let len = f.buffer_length;
                    if let Some(l) = r.last {
                        let n = (h + len - l) % len;
                        // a reader more than half a ring behind skips to the live edge
                        if n > 0 && n <= len / 2 {
                            planar = Some(mxl.read_planar(&cfg.flow, l, n));
                            r.moved = now;
                        }
                    } else {
                        r.moved = now;
                    }
                    r.last = Some(h);
                    true
                }
                _ => false,
            };
            let rate = info.as_ref().map_or(48_000, |f| f.sample_rate.max(8_000)) as f64;
            let mut s = lock();
            if s.cfg[i] != cfg {
                continue; // changed by a POST while we read: next tick
            }
            s.flow_ok[i] = ok;
            let changed = match planar {
                Some(p) => !s.det[i].feed(&cfg, &p, rate, (rate * CHUNK_S) as usize, 0.0).is_empty(),
                // no new samples: the writer stopped (or the flow is gone): silence by the wall clock
                None if !ok || now.duration_since(r.moved) >= STALL => s.det[i].step(&cfg, 0.0, wall),
                None => false,
            };
            if changed {
                let dead = s.det[i].alarm;
                wbs_log::log(wbs_log::Level::Warn, "signal-presence", &format!("M458S {} {} {}", i + 1, name(&cfg, i), if dead { "DEAD AIR" } else { "signal back" }));
                tally(&cfg, i, dead);
            }
        }
    }
}

/// True after the first `start`. Why: the host can call start more than once; the thread starts once.
static STARTED: AtomicBool = AtomicBool::new(false);

/// Starts the reader thread. Why: the plugin's start calls it.
pub fn start() {
    if STARTED.swap(true, Ordering::SeqCst) {
        return;
    }
    wbs_plugin::spawn_named("signal-presence", run);
}

/// The eight detectors as devices. Why: GET /api/plugins, IS-12 and the signal map list them with the flow each reads.
pub fn devices() -> Vec<wbs_plugin::Device> {
    let s = lock();
    (0..COUNT)
        .map(|i| wbs_plugin::Device {
            id: format!("m458s-{}", i + 1),
            label: format!("M458S {} {}", i + 1, name(&s.cfg[i], i)),
            kind: "signal-presence".into(),
            on: !s.cfg[i].flow.is_empty(),
            reads: if s.cfg[i].flow.is_empty() { vec![] } else { vec![s.cfg[i].flow.clone()] },
            endpoints: vec![format!("/api/signal-presence#{}", i + 1)],
            extra: json!({"dead_air": s.det[i].alarm, "threshold_db": s.cfg[i].threshold_db, "hold_s": s.cfg[i].hold_s}),
            ..Default::default()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    /// GET lists eight detectors with their keys.
    #[test]
    fn status_has_eight_detectors() {
        let s = super::status();
        let d = s["detectors"].as_array().unwrap();
        assert_eq!(d.len(), super::COUNT);
        for k in ["n", "flow", "threshold_db", "hold_s", "return_s", "label", "state", "dead_air", "flow_ok"] {
            assert!(d[0].get(k).is_some(), "{k}");
        }
        assert_eq!(d[7]["n"], 8);
    }

    /// The requests of the parameter registry do not look at each flow again: many GETs, one list.
    #[test]
    fn many_gets_make_one_list_of_the_flows() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use wbs_plugin::services::{self, FlowInfo};
        static LISTS: AtomicUsize = AtomicUsize::new(0);
        static FACTS: AtomicUsize = AtomicUsize::new(0);
        struct Fake;
        impl services::Mxl for Fake {
            fn flow_ids(&self) -> Vec<String> {
                LISTS.fetch_add(1, Ordering::Relaxed);
                (0..400).map(|i| format!("f{i}")).collect()
            }
            fn flow_info(&self, id: &str) -> Option<FlowInfo> {
                if !id.starts_with('f') {
                    return None; // a flow of this machine's own settings file
                }
                FACTS.fetch_add(1, Ordering::Relaxed);
                Some(FlowInfo { flow_id: id.into(), label: id.to_uppercase(), domain_id: String::new(), channel_count: 2, sample_rate: 48_000, quantum: 64, buffer_length: 96_000 })
            }
        }
        services::provide_mxl(Box::new(Fake));
        // Another test can have read the empty list before: read until it is the fake's.
        let end = std::time::Instant::now() + 2 * super::FLOWS_KEEP;
        while super::status()["flows"].as_array().unwrap().is_empty() && std::time::Instant::now() < end {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        let (lists, facts) = (LISTS.load(Ordering::Relaxed), FACTS.load(Ordering::Relaxed));
        assert_eq!((lists, facts), (1, 400));
        for _ in 0..8 {
            assert_eq!(super::status()["flows"].as_array().unwrap().len(), 400);
        }
        assert_eq!((LISTS.load(Ordering::Relaxed), FACTS.load(Ordering::Relaxed)), (lists, facts), "no new look");
    }

    /// POST refuses a detector out of range.
    #[test]
    fn post_needs_a_detector_number() {
        let m = |v: serde_json::Value| v.as_object().unwrap().clone();
        assert!(super::post(&m(serde_json::json!({"n": 9, "hold_s": 5}))).is_err());
        assert!(super::post(&m(serde_json::json!({"hold_s": 5}))).is_err());
    }
}
