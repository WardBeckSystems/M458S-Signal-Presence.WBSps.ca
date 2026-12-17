// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! One dead-air detector: its settings and its state machine, with no thread and no flow (so the tests drive it with
//! samples alone).
//!
//! PRESENT ─(peak under THRESHOLD for HOLD s)→ DEAD AIR ─(peak over THRESHOLD for RETURN s)→ PRESENT
//!
//! Time is counted in samples of the flow (media time), not by the wall clock, so the alarm comes at HOLD to the
//! chunk (10 ms), however late the reader thread runs. A flow that stops writing counts as silence by the wall clock
//! (lib.rs), because then there are no samples to count.
//!
//! Why: XTM#117 (DSP audit 1.2): a commentary line, a programme return or a transmitter output that goes silent must
//! light a lamp and set a tally after a hold the operator sets, and clear after the signal is back for RETURN.

use serde_json::{json, Value};

/// THRESHOLD range in dBFS. Why: −80 finds a line with only hiss gone; −20 finds a programme that dropped to a murmur.
pub const THRESH_DB: (f64, f64) = (-80.0, -20.0);
/// HOLD range in seconds. Why: a pause in speech is a few seconds; dead air on a transmitter is called after 10 … 120 s.
pub const HOLD_S: (f64, f64) = (1.0, 120.0);
/// RETURN range in seconds. Why: one word back must not clear a dead-air alarm; a whole phrase does.
pub const RETURN_S: (f64, f64) = (0.0, 60.0);
/// The user label: 8 characters (yellow dot matrix, house rule).
pub const LABEL_MAX: usize = 8;

/// The settings of one detector.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    /// the MXL flow id ("" = off)
    pub flow: String,
    /// one channel (0-based) or None = any channel
    pub channel: Option<usize>,
    /// the level (dBFS, sample peak) under which a chunk is silence
    pub threshold_db: f64,
    /// seconds of silence before the alarm
    pub hold_s: f64,
    /// seconds of signal before the alarm clears
    pub return_s: f64,
    /// the user label, max. 8 characters ("" = the flow's own label)
    pub label: String,
}

impl Default for Config {
    /// −50 dBFS (the SIG line of the IS-07 module), HOLD 10 s, RETURN 2 s, no flow.
    fn default() -> Config {
        Config { flow: String::new(), channel: None, threshold_db: -50.0, hold_s: 10.0, return_s: 2.0, label: String::new() }
    }
}

impl Config {
    /// The settings as JSON. Why: GET and the settings file.
    pub fn json(&self) -> Value {
        json!({"flow": self.flow, "channel": self.channel, "threshold_db": self.threshold_db, "hold_s": self.hold_s, "return_s": self.return_s, "label": self.label})
    }

    /// Takes the keys of `v` that are there, each kept in its range. Gives an error for a wrong type.
    ///
    /// Why: POST changes one setting at a time; the settings file gives all of them.
    pub fn apply(&mut self, v: &Value) -> Result<(), String> {
        let num = |k: &str, (lo, hi): (f64, f64)| -> Result<Option<f64>, String> {
            match v.get(k) {
                None => Ok(None),
                Some(x) => x.as_f64().map(|f| Some(f.clamp(lo, hi))).ok_or(format!("{k}: a number")),
            }
        };
        if let Some(f) = v.get("flow") {
            self.flow = f.as_str().ok_or("flow: a flow id")?.trim().to_string();
        }
        if let Some(c) = v.get("channel") {
            self.channel = if c.is_null() { None } else { Some(c.as_u64().ok_or("channel: a number or null")? as usize) };
        }
        if let Some(f) = num("threshold_db", THRESH_DB)? {
            self.threshold_db = f;
        }
        if let Some(f) = num("hold_s", HOLD_S)? {
            self.hold_s = f;
        }
        if let Some(f) = num("return_s", RETURN_S)? {
            self.return_s = f;
        }
        if let Some(l) = v.get("label") {
            self.label = l.as_str().ok_or("label: text")?.trim().to_uppercase().chars().take(LABEL_MAX).collect();
        }
        Ok(())
    }

    /// The threshold as a linear peak. Why: the detector compares |x| with it.
    pub fn threshold(&self) -> f32 {
        10f64.powf(self.threshold_db / 20.0) as f32
    }
}

/// The state of one detector.
#[derive(Clone, Debug, Default)]
pub struct Detector {
    /// seconds under the threshold, without a break
    pub silent_s: f64,
    /// seconds over the threshold, without a break
    pub present_s: f64,
    /// dead air: true after HOLD s of silence, false after RETURN s of signal
    pub alarm: bool,
    /// the highest |x| of the last chunk (linear)
    pub peak: f32,
}

impl Detector {
    /// Takes one chunk: its peak (linear, over the channels watched) and its length in seconds. Gives true when the
    /// alarm changed.
    ///
    /// Why: the reader thread gives the flow in 10 ms chunks; the tests give the same chunks from a generator.
    pub fn step(&mut self, cfg: &Config, peak: f32, dt: f64) -> bool {
        self.peak = peak;
        let was = self.alarm;
        if peak > cfg.threshold() {
            self.present_s += dt;
            self.silent_s = 0.0;
            if self.alarm && self.present_s >= cfg.return_s - 1e-9 {
                self.alarm = false;
            }
        } else {
            self.silent_s += dt;
            self.present_s = 0.0;
            if !self.alarm && self.silent_s >= cfg.hold_s - 1e-9 {
                self.alarm = true;
            }
        }
        was != self.alarm
    }

    /// Takes planar samples (`chans`, one slice a channel) in chunks of `chunk` frames at `rate` Hz, watching
    /// `cfg.channel` (or all). Gives the times (s from the first sample) at which the alarm changed, with its new value.
    ///
    /// Why: the thread and the golden tests both cut the flow into the same chunks.
    pub fn feed(&mut self, cfg: &Config, chans: &[Vec<f32>], rate: f64, chunk: usize, t0: f64) -> Vec<(f64, bool)> {
        let n = chans.iter().map(Vec::len).min().unwrap_or(0);
        let mut out = Vec::new();
        let mut at = 0;
        while at < n {
            let end = (at + chunk.max(1)).min(n);
            let peak = chans
                .iter()
                .enumerate()
                .filter(|(c, _)| cfg.channel.is_none_or(|w| w == *c))
                .flat_map(|(_, x)| x[at..end].iter())
                .fold(0f32, |m, v| m.max(v.abs()));
            let dt = (end - at) as f64 / rate;
            if self.step(cfg, peak, dt) {
                out.push((t0 + end as f64 / rate, self.alarm));
            }
            at = end;
        }
        out
    }

    /// The state in one word. Why: the face and GET show it.
    pub fn word(&self, cfg: &Config) -> &'static str {
        if cfg.flow.is_empty() {
            "off"
        } else if self.alarm {
            "dead-air"
        } else if self.silent_s > 0.0 {
            "silent"
        } else {
            "present"
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use wbs_generators::Tone;

    const RATE: f64 = 48_000.0;
    /// 10 ms: the thread's chunk.
    const CHUNK: usize = 480;

    /// `secs` of the Generators' POD-33 tone at `db` dBFS, 1 kHz.
    fn tone(db: f64, secs: f64) -> Vec<f32> {
        let mut t = Tone::new(1000.0, db, RATE);
        let mut b = vec![0f64; (secs * RATE) as usize];
        t.fill(&mut b);
        b.into_iter().map(|v| v as f32).collect()
    }

    /// The golden test of #117: tone 5 s, silence 15 s, tone 5 s, HOLD 10 s, RETURN 2 s, fed in 50 ms reads of 10 ms
    /// chunks: DEAD AIR at 15 s and clear at 22 s, each ± 100 ms (in fact to the chunk).
    #[test]
    fn tone_silence_tone_sets_and_clears_within_hold_and_return() {
        let cfg = Config { flow: "wbs-test".into(), hold_s: 10.0, return_s: 2.0, ..Config::default() };
        let mut x = tone(-18.0, 5.0);
        x.extend(vec![0f32; (15.0 * RATE) as usize]);
        x.extend(tone(-18.0, 5.0));
        let stereo = vec![x.clone(), x];
        let mut d = Detector::default();
        let mut changes = Vec::new();
        let read = (0.05 * RATE) as usize;
        let mut at = 0;
        while at < stereo[0].len() {
            let end = (at + read).min(stereo[0].len());
            let part: Vec<Vec<f32>> = stereo.iter().map(|c| c[at..end].to_vec()).collect();
            changes.extend(d.feed(&cfg, &part, RATE, CHUNK, at as f64 / RATE));
            at = end;
        }
        assert_eq!(changes.len(), 2, "{changes:?}");
        assert!(changes[0].1 && (changes[0].0 - 15.0).abs() <= 0.1, "set at {}", changes[0].0);
        assert!(!changes[1].1 && (changes[1].0 - 22.0).abs() <= 0.1, "cleared at {}", changes[1].0);
    }

    /// A tone under the THRESHOLD is silence: −60 dBFS tone, threshold −50, HOLD 1 s.
    #[test]
    fn a_tone_under_the_threshold_is_dead_air() {
        let cfg = Config { flow: "f".into(), hold_s: 1.0, ..Config::default() };
        let mut d = Detector::default();
        let ch = d.feed(&cfg, &[tone(-60.0, 2.0)], RATE, CHUNK, 0.0);
        assert_eq!(ch.len(), 1);
        assert!((ch[0].0 - 1.0).abs() <= 0.011);
    }

    /// Short gaps (speech pauses) under HOLD never set the alarm, and one word under RETURN does not clear it.
    #[test]
    fn gaps_under_hold_and_words_under_return_change_nothing() {
        let cfg = Config { flow: "f".into(), hold_s: 3.0, return_s: 2.0, ..Config::default() };
        let mut d = Detector::default();
        let mut x = Vec::new();
        for _ in 0..5 {
            x.extend(tone(-24.0, 0.5));
            x.extend(vec![0f32; (2.5 * RATE) as usize]);
        }
        assert!(d.feed(&cfg, &[x], RATE, CHUNK, 0.0).is_empty());
        let mut x = vec![0f32; (4.0 * RATE) as usize];
        x.extend(tone(-24.0, 1.0));
        x.extend(vec![0f32; RATE as usize]);
        let ch = d.feed(&cfg, &[x], RATE, CHUNK, 0.0);
        assert_eq!(ch.len(), 1, "set once, not cleared by one second of signal: {ch:?}");
    }

    /// One channel watched: signal on the other channel does not count.
    #[test]
    fn a_picked_channel_ignores_the_others() {
        let cfg = Config { flow: "f".into(), channel: Some(1), hold_s: 1.0, ..Config::default() };
        let mut d = Detector::default();
        let ch = d.feed(&cfg, &[tone(-10.0, 2.0), vec![0f32; 96_000]], RATE, CHUNK, 0.0);
        assert_eq!(ch.len(), 1);
    }

    /// POST values are kept in their ranges; the label is 8 capitals.
    #[test]
    fn settings_are_clamped() {
        let mut c = Config::default();
        c.apply(&json!({"threshold_db": -100, "hold_s": 500, "return_s": -1, "label": "commentary 1", "channel": 1})).unwrap();
        assert_eq!((c.threshold_db, c.hold_s, c.return_s, c.label.as_str(), c.channel), (-80.0, 120.0, 0.0, "COMMENTA", Some(1)));
        assert!(c.apply(&json!({"hold_s": "x"})).is_err());
    }
}
