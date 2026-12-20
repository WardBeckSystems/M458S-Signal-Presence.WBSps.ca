// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! One dead-air detector: its settings and its state machine, with no thread and no flow (so the tests drive it with
//! samples alone).
//!
//! PRESENT ─(peak under THRESHOLD for HOLD seconds)→ DEAD AIR ─(peak over THRESHOLD for RETURN seconds)→ PRESENT
//!
//! Time is counted in samples of the flow (media time), not by the wall clock, so the alarm comes at HOLD to the
//! chunk (10 milliseconds), however late the reader thread runs. A flow that stops writing counts as silence by the wall clock
//! (lib.rs), because then there are no samples to count.
//!
//! Why: the XTM (Ward-Beck XTM console) issue XTM#117 (DSP (Digital Signal Processing) audit 1.2): a commentary line,
//! a programme return or a transmitter output that goes silent must light a lamp and set a tally after a hold the
//! operator sets, and clear after the signal is back for RETURN.

use serde_json::{json, Value};

/// THRESHOLD range in dBFS. Why: −80 finds a line with only hiss gone; −20 finds a programme that dropped to a murmur.
pub const THRESHOLD_DECIBELS: (f64, f64) = (-80.0, -20.0);
/// HOLD range in seconds. Why: a pause in speech is a few seconds; dead air on a transmitter is called after 10 … 120 s.
pub const HOLD_SECONDS: (f64, f64) = (1.0, 120.0);
/// RETURN range in seconds. Why: one word back must not clear a dead-air alarm; a whole phrase does.
pub const RETURN_SECONDS: (f64, f64) = (0.0, 60.0);
/// The user label: 8 characters (yellow dot matrix, house rule).
pub const LABEL_LONGEST: usize = 8;

/// The settings of one detector.
#[derive(Clone, Debug, PartialEq)]
pub struct Settings {
    /// the MXL (Media eXchange Layer) flow identifier ("" = off)
    pub flow: String,
    /// one channel (0-based) or None = any channel
    pub channel: Option<usize>,
    /// the level (dBFS, sample peak) under which a chunk is silence
    pub threshold_decibels: f64,
    /// seconds of silence before the alarm
    pub hold_seconds: f64,
    /// seconds of signal before the alarm clears
    pub return_seconds: f64,
    /// the user label, at most 8 characters ("" = the flow's own label)
    pub label: String,
}

impl Default for Settings {
    /// −50 dBFS (the `SIG` line of the IS-07 module), HOLD 10 seconds, RETURN 2 seconds, no flow.
    fn default() -> Settings {
        Settings { flow: String::new(), channel: None, threshold_decibels: -50.0, hold_seconds: 10.0, return_seconds: 2.0, label: String::new() }
    }
}

impl Settings {
    /// The settings as JSON (JavaScript Object Notation). Why: GET and the settings file.
    pub fn json(&self) -> Value {
        json!({"flow": self.flow, "channel": self.channel, "threshold_db": self.threshold_decibels, "hold_s": self.hold_seconds, "return_s": self.return_seconds, "label": self.label})
    }

    /// Takes the keys of `values` that are there, each kept in its range. Gives an error for a wrong type.
    ///
    /// Why: POST changes one setting at a time; the settings file gives all of them.
    pub fn apply(&mut self, values: &Value) -> Result<(), String> {
        let number_in_range = |key: &str, (lowest, highest): (f64, f64)| -> Result<Option<f64>, String> {
            match values.get(key) {
                None => Ok(None),
                Some(given) => given.as_f64().map(|number| Some(number.clamp(lowest, highest))).ok_or(format!("{key}: a number")),
            }
        };
        if let Some(flow) = values.get("flow") {
            self.flow = flow.as_str().ok_or("flow: a flow id")?.trim().to_string();
        }
        if let Some(channel) = values.get("channel") {
            self.channel = if channel.is_null() { None } else { Some(channel.as_u64().ok_or("channel: a number or null")? as usize) };
        }
        if let Some(number) = number_in_range("threshold_db", THRESHOLD_DECIBELS)? {
            self.threshold_decibels = number;
        }
        if let Some(number) = number_in_range("hold_s", HOLD_SECONDS)? {
            self.hold_seconds = number;
        }
        if let Some(number) = number_in_range("return_s", RETURN_SECONDS)? {
            self.return_seconds = number;
        }
        if let Some(label) = values.get("label") {
            self.label = label.as_str().ok_or("label: text")?.trim().to_uppercase().chars().take(LABEL_LONGEST).collect();
        }
        Ok(())
    }

    /// The threshold as a linear peak. Why: the detector compares the size of each sample with it.
    pub fn threshold(&self) -> f32 {
        10f64.powf(self.threshold_decibels / 20.0) as f32
    }
}

/// The state of one detector.
#[derive(Clone, Debug, Default)]
pub struct Detector {
    /// seconds under the threshold, without a break
    pub silent_seconds: f64,
    /// seconds over the threshold, without a break
    pub present_seconds: f64,
    /// dead air: true after HOLD seconds of silence, false after RETURN seconds of signal
    pub alarm: bool,
    /// the highest sample size of the last chunk (linear)
    pub peak: f32,
}

impl Detector {
    /// Takes one chunk: its peak (linear, over the channels watched) and its length in seconds. Gives true when the
    /// alarm changed.
    ///
    /// Why: the reader thread gives the flow in 10 millisecond chunks; the tests give the same chunks from a generator.
    pub fn step(&mut self, settings: &Settings, peak: f32, seconds: f64) -> bool {
        self.peak = peak;
        let was = self.alarm;
        if peak > settings.threshold() {
            self.present_seconds += seconds;
            self.silent_seconds = 0.0;
            if self.alarm && self.present_seconds >= settings.return_seconds - 1e-9 {
                self.alarm = false;
            }
        } else {
            self.silent_seconds += seconds;
            self.present_seconds = 0.0;
            if !self.alarm && self.silent_seconds >= settings.hold_seconds - 1e-9 {
                self.alarm = true;
            }
        }
        was != self.alarm
    }

    /// Takes planar samples (`channels`, one slice a channel) in chunks of `chunk` frames at `rate` hertz, watching
    /// `settings.channel` (or all). Gives the times (seconds from the first sample, which is at `start_seconds`) at
    /// which the alarm changed, with its new value.
    ///
    /// Why: the thread and the golden tests both cut the flow into the same chunks.
    pub fn feed(&mut self, settings: &Settings, channels: &[Vec<f32>], rate: f64, chunk: usize, start_seconds: f64) -> Vec<(f64, bool)> {
        let frame_count = channels.iter().map(Vec::len).min().unwrap_or(0);
        let mut out = Vec::new();
        let mut at = 0;
        while at < frame_count {
            let end = (at + chunk.max(1)).min(frame_count);
            let peak = channels
                .iter()
                .enumerate()
                .filter(|(channel_index, _)| settings.channel.is_none_or(|watched| watched == *channel_index))
                .flat_map(|(_, channel)| channel[at..end].iter())
                .fold(0f32, |highest, sample| highest.max(sample.abs()));
            let seconds = (end - at) as f64 / rate;
            if self.step(settings, peak, seconds) {
                out.push((start_seconds + end as f64 / rate, self.alarm));
            }
            at = end;
        }
        out
    }

    /// The state in one word. Why: the face and GET show it.
    pub fn word(&self, settings: &Settings) -> &'static str {
        if settings.flow.is_empty() {
            "off"
        } else if self.alarm {
            "dead-air"
        } else if self.silent_seconds > 0.0 {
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
    /// 10 milliseconds: the thread's chunk.
    const CHUNK: usize = 480;

    /// `seconds` of the Generators' POD-33 tone at `level_decibels` dBFS, 1 kilohertz.
    fn tone(level_decibels: f64, seconds: f64) -> Vec<f32> {
        let mut generator = Tone::new(1000.0, level_decibels, RATE);
        let mut buffer = vec![0f64; (seconds * RATE) as usize];
        generator.fill(&mut buffer);
        buffer.into_iter().map(|sample| sample as f32).collect()
    }

    /// The golden test of #117: tone 5 seconds, silence 15 seconds, tone 5 seconds, HOLD 10 seconds, RETURN 2 seconds,
    /// fed in 50 millisecond reads of 10 millisecond chunks: DEAD AIR at 15 seconds and clear at 22 seconds, each
    /// ± 100 milliseconds (in fact to the chunk).
    #[test]
    fn tone_silence_tone_sets_and_clears_within_hold_and_return() {
        let settings = Settings { flow: "wbs-test".into(), hold_seconds: 10.0, return_seconds: 2.0, ..Settings::default() };
        let mut programme = tone(-18.0, 5.0);
        programme.extend(vec![0f32; (15.0 * RATE) as usize]);
        programme.extend(tone(-18.0, 5.0));
        let stereo = [programme.clone(), programme];
        let mut detector = Detector::default();
        let mut changes = Vec::new();
        let read = (0.05 * RATE) as usize;
        let mut at = 0;
        while at < stereo[0].len() {
            let end = (at + read).min(stereo[0].len());
            let part: Vec<Vec<f32>> = stereo.iter().map(|channel| channel[at..end].to_vec()).collect();
            changes.extend(detector.feed(&settings, &part, RATE, CHUNK, at as f64 / RATE));
            at = end;
        }
        assert_eq!(changes.len(), 2, "{changes:?}");
        assert!(changes[0].1 && (changes[0].0 - 15.0).abs() <= 0.1, "set at {}", changes[0].0);
        assert!(!changes[1].1 && (changes[1].0 - 22.0).abs() <= 0.1, "cleared at {}", changes[1].0);
    }

    /// A tone under the THRESHOLD is silence: −60 dBFS tone, threshold −50, HOLD 1 second.
    #[test]
    fn a_tone_under_the_threshold_is_dead_air() {
        let settings = Settings { flow: "f".into(), hold_seconds: 1.0, ..Settings::default() };
        let mut detector = Detector::default();
        let changes = detector.feed(&settings, &[tone(-60.0, 2.0)], RATE, CHUNK, 0.0);
        assert_eq!(changes.len(), 1);
        assert!((changes[0].0 - 1.0).abs() <= 0.011);
    }

    /// Short gaps (speech pauses) under HOLD never set the alarm, and one word under RETURN does not clear it.
    #[test]
    fn gaps_under_hold_and_words_under_return_change_nothing() {
        let settings = Settings { flow: "f".into(), hold_seconds: 3.0, return_seconds: 2.0, ..Settings::default() };
        let mut detector = Detector::default();
        let mut programme = Vec::new();
        for _ in 0..5 {
            programme.extend(tone(-24.0, 0.5));
            programme.extend(vec![0f32; (2.5 * RATE) as usize]);
        }
        assert!(detector.feed(&settings, &[programme], RATE, CHUNK, 0.0).is_empty());
        let mut programme = vec![0f32; (4.0 * RATE) as usize];
        programme.extend(tone(-24.0, 1.0));
        programme.extend(vec![0f32; RATE as usize]);
        let changes = detector.feed(&settings, &[programme], RATE, CHUNK, 0.0);
        assert_eq!(changes.len(), 1, "set once, not cleared by one second of signal: {changes:?}");
    }

    /// One channel watched: signal on the other channel does not count.
    #[test]
    fn a_picked_channel_ignores_the_others() {
        let settings = Settings { flow: "f".into(), channel: Some(1), hold_seconds: 1.0, ..Settings::default() };
        let mut detector = Detector::default();
        let changes = detector.feed(&settings, &[tone(-10.0, 2.0), vec![0f32; 96_000]], RATE, CHUNK, 0.0);
        assert_eq!(changes.len(), 1);
    }

    /// POST values are kept in their ranges; the label is 8 capitals.
    #[test]
    fn settings_are_clamped() {
        let mut settings = Settings::default();
        settings.apply(&json!({"threshold_db": -100, "hold_s": 500, "return_s": -1, "label": "commentary 1", "channel": 1})).unwrap();
        assert_eq!((settings.threshold_decibels, settings.hold_seconds, settings.return_seconds, settings.label.as_str(), settings.channel), (-80.0, 120.0, 0.0, "COMMENTA", Some(1)));
        assert!(settings.apply(&json!({"hold_s": "x"})).is_err());
    }
}
