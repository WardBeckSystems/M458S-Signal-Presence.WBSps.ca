// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Finds dead air in samples of your own with the detector of the M458S: 1 s of signal, then 3 s of silence.

use wbs_signal_presence::detector::{Config, Detector};

fn main() {
    let cfg = Config { threshold_db: -50.0, hold_s: 2.0, ..Config::default() };
    let mut samples = vec![0.5_f32; 48_000];
    samples.resize(4 * 48_000, 0.0);
    // chunks of 480 frames (10 ms at 48 kHz), the first sample at 0 s
    let changes = Detector::default().feed(&cfg, &[samples], 48_000.0, 480, 0.0);
    println!("dead air from {:.2} s", changes[0].0);
    assert!(changes.len() == 1 && changes[0].1 && (changes[0].0 - 3.0).abs() < 0.02);
}
