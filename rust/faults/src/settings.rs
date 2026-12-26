// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The settings of one detector: which flow and channel it watches, and each condition's threshold, HOLD and RETURN.

use serde_json::{json, Map, Value};

/// THRESHOLD range in dBFS. Why: −80 finds a line with only hiss gone; −20 finds a programme that dropped to a murmur.
pub const THRESHOLD_DECIBELS: (f64, f64) = (-80.0, -20.0);
/// HOLD range in seconds. Why: a pause in speech is a few seconds; dead air on a transmitter is called after 10 … 120 s.
pub const HOLD_SECONDS: (f64, f64) = (1.0, 120.0);
/// RETURN range in seconds. Why: one word back must not clear a dead-air alarm; a whole phrase does.
pub const RETURN_SECONDS: (f64, f64) = (0.0, 60.0);
/// Clipping: the true-peak ceiling in decibels true peak. Why: delivery rules allow −1 or −2, a converter clips at 0.
pub const CLIP_CEILING_DECIBELS: (f64, f64) = (-9.0, 0.0);
/// Clipping: consecutive full-scale samples that count as clipped. Why: one sample at full scale can be a legal peak.
pub const CLIP_SAMPLES: (f64, f64) = (1.0, 100.0);
/// Clipping: HOLD in seconds (0 = at once). Why: one clipped word is a fault.
pub const CLIP_HOLD_SECONDS: (f64, f64) = (0.0, 10.0);
/// Phase: the correlation under which a stereo pair is inverted. Why: unrelated stereo reads near 0, so only below 0.
pub const PHASE_CORRELATION: (f64, f64) = (-1.0, 0.0);
/// Phase and loudness: HOLD in seconds. Why: a wide effect or a loud sting is short.
pub const FAULT_HOLD_SECONDS: (f64, f64) = (0.0, 120.0);
/// Loudness limits in LUFS (Loudness Units relative to Full Scale). Why: from a quiet drama to a hot commercial.
pub const LOUDNESS_LIMIT: (f64, f64) = (-60.0, 0.0);
/// The user label: 8 characters (yellow dot matrix, house rule).
pub const LABEL_LONGEST: usize = 8;

/// The settings of one detector: each condition with its threshold, HOLD and RETURN.
///
/// Dead channel takes the THRESHOLD, HOLD and RETURN of silence; the two loudness conditions share one HOLD and RETURN.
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
    /// one channel silent while another has signal raises an alarm
    pub dead_channel_on: bool,
    /// the clipping condition
    pub clip_on: bool,
    /// the phase inversion condition
    pub phase_on: bool,
    /// the short-term (3 s) loudness condition
    pub short_term_on: bool,
    /// the integrated (gated programme) loudness condition
    pub integrated_on: bool,
    /// a true peak over this (decibels true peak) is clipping
    pub clip_ceiling_decibels: f64,
    /// this many consecutive full-scale samples are clipping
    pub clip_samples: f64,
    /// seconds of clipping before the alarm
    pub clip_hold_seconds: f64,
    /// seconds without clipping before the alarm clears
    pub clip_return_seconds: f64,
    /// a pair correlated under this is inverted
    pub phase_correlation: f64,
    /// seconds of inversion before the alarm
    pub phase_hold_seconds: f64,
    /// seconds in phase before the alarm clears
    pub phase_return_seconds: f64,
    /// short-term loudness under this (LUFS) is a fault
    pub short_term_minimum: f64,
    /// short-term loudness over this (LUFS) is a fault
    pub short_term_maximum: f64,
    /// integrated loudness under this (LUFS) is a fault
    pub integrated_minimum: f64,
    /// integrated loudness over this (LUFS) is a fault
    pub integrated_maximum: f64,
    /// seconds outside the limits before the alarm
    pub loudness_hold_seconds: f64,
    /// seconds inside the limits before the alarm clears
    pub loudness_return_seconds: f64,
}

impl Default for Settings {
    /// −50 dBFS (the `SIG` line of the IS-07 module), HOLD 10 seconds, RETURN 2 seconds, no flow. Clipping and phase on;
    /// dead channel and the loudness limits off, because a 5.1 flow can carry stereo alone and each programme has its
    /// own loudness target (the limits start at EBU (European Broadcasting Union) R 128: −23 ±1 LUFS).
    fn default() -> Settings {
        Settings {
            flow: String::new(),
            channel: None,
            threshold_decibels: -50.0,
            hold_seconds: 10.0,
            return_seconds: 2.0,
            label: String::new(),
            dead_channel_on: false,
            clip_on: true,
            phase_on: true,
            short_term_on: false,
            integrated_on: false,
            clip_ceiling_decibels: -1.0,
            clip_samples: 3.0,
            clip_hold_seconds: 0.0,
            clip_return_seconds: 2.0,
            phase_correlation: -0.8,
            phase_hold_seconds: 2.0,
            phase_return_seconds: 2.0,
            short_term_minimum: -36.0,
            short_term_maximum: -18.0,
            integrated_minimum: -24.0,
            integrated_maximum: -22.0,
            loudness_hold_seconds: 3.0,
            loudness_return_seconds: 3.0,
        }
    }
}

impl Settings {
    /// The settings as JSON (JavaScript Object Notation). Why: GET and the settings file.
    pub fn json(&self) -> Value {
        let mut settings = Map::new();
        let mut put = |key: &str, value: Value| {
            settings.insert(key.to_string(), value);
        };
        put("flow", json!(self.flow));
        put("channel", json!(self.channel));
        put("threshold_db", json!(self.threshold_decibels));
        put("hold_s", json!(self.hold_seconds));
        put("return_s", json!(self.return_seconds));
        put("label", json!(self.label));
        put("dead_channel_on", json!(self.dead_channel_on));
        put("clip_on", json!(self.clip_on));
        put("phase_on", json!(self.phase_on));
        put("short_term_on", json!(self.short_term_on));
        put("integrated_on", json!(self.integrated_on));
        put("clip_ceiling_decibels", json!(self.clip_ceiling_decibels));
        put("clip_samples", json!(self.clip_samples));
        put("clip_hold_seconds", json!(self.clip_hold_seconds));
        put("clip_return_seconds", json!(self.clip_return_seconds));
        put("phase_correlation", json!(self.phase_correlation));
        put("phase_hold_seconds", json!(self.phase_hold_seconds));
        put("phase_return_seconds", json!(self.phase_return_seconds));
        put("short_term_minimum", json!(self.short_term_minimum));
        put("short_term_maximum", json!(self.short_term_maximum));
        put("integrated_minimum", json!(self.integrated_minimum));
        put("integrated_maximum", json!(self.integrated_maximum));
        put("loudness_hold_seconds", json!(self.loudness_hold_seconds));
        put("loudness_return_seconds", json!(self.loudness_return_seconds));
        Value::Object(settings)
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
        if let Some(given) = values.get("dead_channel_on") {
            self.dead_channel_on = given.as_bool().ok_or("dead_channel_on: true or false")?;
        }
        if let Some(given) = values.get("clip_on") {
            self.clip_on = given.as_bool().ok_or("clip_on: true or false")?;
        }
        if let Some(given) = values.get("phase_on") {
            self.phase_on = given.as_bool().ok_or("phase_on: true or false")?;
        }
        if let Some(given) = values.get("short_term_on") {
            self.short_term_on = given.as_bool().ok_or("short_term_on: true or false")?;
        }
        if let Some(given) = values.get("integrated_on") {
            self.integrated_on = given.as_bool().ok_or("integrated_on: true or false")?;
        }
        if let Some(number) = number_in_range("clip_ceiling_decibels", CLIP_CEILING_DECIBELS)? {
            self.clip_ceiling_decibels = number;
        }
        if let Some(number) = number_in_range("clip_samples", CLIP_SAMPLES)? {
            self.clip_samples = number;
        }
        if let Some(number) = number_in_range("clip_hold_seconds", CLIP_HOLD_SECONDS)? {
            self.clip_hold_seconds = number;
        }
        if let Some(number) = number_in_range("clip_return_seconds", RETURN_SECONDS)? {
            self.clip_return_seconds = number;
        }
        if let Some(number) = number_in_range("phase_correlation", PHASE_CORRELATION)? {
            self.phase_correlation = number;
        }
        if let Some(number) = number_in_range("phase_hold_seconds", FAULT_HOLD_SECONDS)? {
            self.phase_hold_seconds = number;
        }
        if let Some(number) = number_in_range("phase_return_seconds", RETURN_SECONDS)? {
            self.phase_return_seconds = number;
        }
        if let Some(number) = number_in_range("short_term_minimum", LOUDNESS_LIMIT)? {
            self.short_term_minimum = number;
        }
        if let Some(number) = number_in_range("short_term_maximum", LOUDNESS_LIMIT)? {
            self.short_term_maximum = number;
        }
        if let Some(number) = number_in_range("integrated_minimum", LOUDNESS_LIMIT)? {
            self.integrated_minimum = number;
        }
        if let Some(number) = number_in_range("integrated_maximum", LOUDNESS_LIMIT)? {
            self.integrated_maximum = number;
        }
        if let Some(number) = number_in_range("loudness_hold_seconds", FAULT_HOLD_SECONDS)? {
            self.loudness_hold_seconds = number;
        }
        if let Some(number) = number_in_range("loudness_return_seconds", RETURN_SECONDS)? {
            self.loudness_return_seconds = number;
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
