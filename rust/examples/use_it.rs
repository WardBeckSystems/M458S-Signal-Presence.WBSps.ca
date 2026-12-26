// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Finds dead air in samples of your own with the detector of the M458S: 1 second of signal, then 3 seconds of silence.

use wbs_signal_presence::detectors::{Settings, Detector};

fn main() {
    let settings = Settings { threshold_decibels: -50.0, hold_seconds: 2.0, ..Settings::default() };
    let mut samples = vec![0.5_f32; 48_000];
    samples.resize(4 * 48_000, 0.0);
    // chunks of 480 frames (10 milliseconds at 48 kilohertz), the first sample at 0 seconds
    let changes = Detector::default().feed(&settings, &[samples], 48_000.0, 480, 0.0);
    println!("dead air from {:.2} s", changes[0].0);
    assert!(changes.len() == 1 && changes[0].1 && (changes[0].0 - 3.0).abs() < 0.02);
}
