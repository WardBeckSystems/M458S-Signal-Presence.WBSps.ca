// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! M458S Signal Presence Indicator: eight probes. The XTM (Ward-Beck XTM console) shows them as the ANALYZERS ▸ PRESENCE rack.
//!
//! Why: XTM#117 (DSP (Digital Signal Processing) audit 1.2, 2026|59): a commentary line, a programme return or a transmitter output that goes
//! silent must light a lamp, raise the yellow dot alarm and set a tally another system can act on, after a hold the
//! operator sets. XTM#286 adds dead channel, clipping, phase inversion and loudness limits. The model number is of the
//! M458 family (Quad Peak Overload Indicator), S for signal (user, 2026-12-13: WBS (Ward-Beck Systems) catalogue
//! numbers, each module its own repository).
//!
//! Each probe watches one MXL (Media eXchange Layer) flow (any channel, or one) and gives:
//! - its four lamps and state on the face (GET /api/signal-presence),
//! - IS-07 tallies in the Tap's tally store (wbs-tally): `signal-presence/<n>` (true = dead air) and
//!   `signal-presence/<n>/clip`, `/phase`, `/loudness`, `/dead_channel`; once a channel (or pair) has alarmed, also
//!   `/clip/<channel>`, `/dead_channel/<channel>` and `/phase/<first channel>`,
//! - the same as parameters for LOGIC, IS-12 and the API (Application Programming Interface) card (plugin.rs).
//!
//! Files: faults/ (the crate wbs-fault-detectors: settings and state machines, tested on the Generators' tone),
//! plugin.rs (the host), this file (the shared state, the reader thread, the API and the settings file
//! signal-presence.json).
//!
//! API:
//! - GET  /api/signal-presence: {detectors: [{n, flow, channel, label, every setting, state, dead_air, dead_channel,
//!   clip, phase, loudness, short_term_fault, integrated_fault, dead_channels, clip_channels, inverted_pairs, level_db,
//!   silent_s, true_peak_decibels, correlation, short_term_lufs, integrated_lufs, flow_ok, flow_label, channels}],
//!   flows: [{id, label, channels}]}
//! - POST /api/signal-presence: {"n": 1 … 8, any setting?, "reset"?: true (a new integrated measurement)}

mod plugin;
pub use plugin::plug;
/// The detectors themselves, with no host: XTM#269 (the changeover) uses them too.
pub use wbs_fault_detectors as detectors;

use std::collections::BTreeMap;
use wbs_fault_detectors::{Alarms, Probe, Settings};
use serde_json::{json, Value};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

/// Detectors in the rack. Why: eight M458S modules (and two blanks) make a rack of ten.
pub const COUNT: usize = 8;
/// The reader's tick. Why: 50 milliseconds keeps the reads small; the time is counted in samples, so the tick sets no error.
const TICK: Duration = Duration::from_millis(50);
/// A flow whose head has not moved for this long counts as silence by the wall clock. Why: a stopped writer gives no
/// samples to count, and a stopped writer is dead air too.
const STALL: Duration = Duration::from_millis(250);

/// The shared state: the settings and the probe of each detector, whether its flow answers, and the tallies it has set.
struct State {
    settings: Vec<Settings>,
    probes: Vec<Probe>,
    flow_ok: Vec<bool>,
    /// the tallies set so far: path → (label, value)
    published: Vec<BTreeMap<String, (String, bool)>>,
}

fn state() -> &'static Mutex<State> {
    static STATE: OnceLock<Mutex<State>> = OnceLock::new();
    STATE.get_or_init(|| {
        let settings = load();
        Mutex::new(State { probes: vec![Probe::default(); COUNT], flow_ok: vec![false; COUNT], published: vec![BTreeMap::new(); COUNT], settings })
    })
}

/// Locks the state; a poisoned lock still gives it. Why: a panic in one caller must not stop the alarms.
fn lock() -> MutexGuard<'static, State> {
    state().lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The path of signal-presence.json: beside the Tap log. Why: every Tap setting file is there.
fn save_path() -> std::path::PathBuf {
    wbs_log::log_path().with_file_name("signal-presence.json")
}

/// Reads the eight settings; a missing or bad file gives the defaults. Why: the settings stay after a restart.
fn load() -> Vec<Settings> {
    let mut out = vec![Settings::default(); COUNT];
    let saved: Value = std::fs::read_to_string(save_path()).ok().and_then(|text| serde_json::from_str(&text).ok()).unwrap_or(Value::Null);
    for (settings, saved_detector) in out.iter_mut().zip(saved["detectors"].as_array().into_iter().flatten()) {
        let _ = settings.apply(saved_detector);
    }
    out
}

/// Writes the eight settings. Why: `load` reads them back; a write error is ignored (the alarms keep running).
fn save(settings: &[Settings]) {
    let saved = json!({"detectors": settings.iter().map(Settings::json).collect::<Vec<_>>()});
    let _ = std::fs::write(save_path(), saved.to_string());
}

/// The label of detector `detector_index` for the tally and the devices: the user label, else the flow, else "M458S n".
fn name(settings: &Settings, detector_index: usize) -> String {
    if !settings.label.is_empty() {
        settings.label.clone()
    } else if !settings.flow.is_empty() {
        settings.flow.clone()
    } else {
        format!("M458S {}", detector_index + 1)
    }
}

/// The tallies of probe `n` (1-based): (path, what the label says, value).
///
/// The five of the flow are always there; one of a channel or a pair only while it is in alarm.
fn tally_values(number: usize, alarms: &Alarms) -> Vec<(String, String, bool)> {
    let base = format!("signal-presence/{number}");
    let mut values = vec![
        (base.clone(), "DEAD AIR".to_string(), alarms.dead_air),
        (format!("{base}/dead_channel"), "DEAD CHANNEL".to_string(), !alarms.dead_channels.is_empty()),
        (format!("{base}/clip"), "CLIP".to_string(), !alarms.clipped_channels.is_empty()),
        (format!("{base}/phase"), "PHASE".to_string(), !alarms.inverted_pairs.is_empty()),
        (format!("{base}/loudness"), "LOUDNESS".to_string(), alarms.short_term || alarms.integrated),
    ];
    for &channel in &alarms.dead_channels {
        values.push((format!("{base}/dead_channel/{}", channel + 1), format!("DEAD CHANNEL {}", channel + 1), true));
    }
    for &channel in &alarms.clipped_channels {
        values.push((format!("{base}/clip/{}", channel + 1), format!("CLIP CH {}", channel + 1), true));
    }
    for &first in &alarms.inverted_pairs {
        values.push((format!("{base}/phase/{}", first + 1), format!("PHASE CH {}-{}", first + 1, first + 2), true));
    }
    values
}

/// Sets the IS-07 tallies of detector `detector_index` and logs each change. Why: another system acts on a fault through IS-07.
fn publish(state: &mut State, detector_index: usize) {
    let (number, settings) = (detector_index + 1, &state.settings[detector_index]);
    let published = &mut state.published[detector_index];
    if settings.flow.is_empty() && published.is_empty() {
        return;
    }
    let name = name(settings, detector_index);
    let mut values: BTreeMap<String, (String, bool)> =
        tally_values(number, &state.probes[detector_index].alarms()).into_iter().map(|(path, what, on)| (path, (format!("M458S {number} · {what} · {name}"), on))).collect();
    // a channel that is no longer in alarm: its tally goes false
    for (path, (label, _)) in published.iter() {
        values.entry(path.clone()).or_insert_with(|| (label.clone(), false));
    }
    for (path, (label, on)) in &values {
        let was = published.get(path).is_some_and(|(_, was)| *was);
        if *on != was {
            wbs_log::log(wbs_log::Level::Warn, "signal-presence", &format!("{label}: {}", if *on { "ALARM" } else { "clear" }));
        }
        if published.get(path) != Some(&(label.clone(), *on)) {
            wbs_tally::set(path, label, "PRESENCE", json!(on), "signal-presence");
        }
    }
    *published = values;
}

/// The level of a linear peak in dBFS, rounded to 0.1 (None at silence). Why: GET; JSON (JavaScript Object Notation) has no −∞.
fn level_decibels(peak: f32) -> Option<f64> {
    (peak > 0.0).then(|| ((20.0 * (peak as f64).log10()) * 10.0).round() / 10.0)
}

/// How long the list of flows is kept. Why: see `flows`; a new flow is in the face's list after this time at most.
const FLOWS_KEEP: Duration = Duration::from_secs(5);

/// One flow as GET gives it. Why: the list and a detector's own flow have the same fields.
fn flow_json(flow: wbs_plugin::services::FlowInformation) -> Value {
    json!({"id": flow.flow_id, "label": flow.label, "channels": flow.channel_count})
}

/// Gives all flows, read again after `FLOWS_KEEP`.
///
/// Why: the parameter registry reads GET each 2 s for ever (4 times a second while a page or a controller looks), only
/// for the lamps and the settings. The look at the facts of 400 flows each time was 17 % of a core on an idle Tap
/// (Ward-Beck-Audio-Tap#38).
fn flows() -> std::sync::Arc<Vec<Value>> {
    type Kept = Option<(Instant, std::sync::Arc<Vec<Value>>)>;
    static KEPT: Mutex<Kept> = Mutex::new(None);
    let mut kept = KEPT.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some((_, list)) = kept.as_ref().filter(|(taken, _)| taken.elapsed() < FLOWS_KEEP) {
        return list.clone();
    }
    let mxl = wbs_plugin::services::mxl();
    let list = std::sync::Arc::new(mxl.flow_ids().into_iter().filter_map(|id| mxl.flow_information(&id)).map(flow_json).collect::<Vec<_>>());
    *kept = Some((Instant::now(), list.clone()));
    list
}

/// Gives GET /api/signal-presence. Why: the face draws its lamps and screens from it.
pub fn status() -> Value {
    let flows = flows();
    // A flow that a POST just gave can be newer than the list.
    let newer: Vec<Value> = lock().settings.iter().map(|settings| settings.flow.clone()).filter(|id| !id.is_empty() && !flows.iter().any(|flow| flow["id"] == id.as_str())).filter_map(|id| wbs_plugin::services::mxl().flow_information(&id)).map(flow_json).collect();
    let state = lock();
    let detector_list: Vec<Value> = (0..COUNT)
        .map(|detector_index| {
            let (settings, probe) = (&state.settings[detector_index], &state.probes[detector_index]);
            let (detector, alarms) = (&probe.silence, probe.alarms());
            let flow_facts = flows.iter().chain(&newer).find(|flow| flow["id"] == settings.flow.as_str());
            let mut detector_json = settings.json();
            detector_json["n"] = json!(detector_index + 1);
            detector_json["state"] = json!(if !settings.flow.is_empty() && !state.flow_ok[detector_index] && !detector.alarm { "no-flow" } else { detector.word(settings) });
            detector_json["dead_air"] = json!(detector.alarm);
            detector_json["level_db"] = json!(level_decibels(detector.peak));
            detector_json["dead_channel"] = json!(!alarms.dead_channels.is_empty());
            detector_json["clip"] = json!(!alarms.clipped_channels.is_empty());
            detector_json["phase"] = json!(!alarms.inverted_pairs.is_empty());
            detector_json["loudness"] = json!(alarms.short_term || alarms.integrated);
            detector_json["short_term_fault"] = json!(alarms.short_term);
            detector_json["integrated_fault"] = json!(alarms.integrated);
            detector_json["dead_channels"] = json!(alarms.dead_channels.iter().map(|channel| channel + 1).collect::<Vec<_>>());
            detector_json["clip_channels"] = json!(alarms.clipped_channels.iter().map(|channel| channel + 1).collect::<Vec<_>>());
            detector_json["inverted_pairs"] = json!(alarms.inverted_pairs.iter().map(|first| [first + 1, first + 2]).collect::<Vec<_>>());
            detector_json["true_peak_decibels"] = json!(level_decibels(probe.true_peak));
            detector_json["correlation"] = json!(probe.correlation().map(|correlation| (correlation * 100.0).round() / 100.0));
            detector_json["short_term_lufs"] = json!(probe.short_term_loudness().filter(|loudness| loudness.is_finite()).map(|loudness| (loudness * 10.0).round() / 10.0));
            detector_json["integrated_lufs"] = json!(probe.integrated_loudness().map(|loudness| (loudness * 10.0).round() / 10.0));
            detector_json["silent_s"] = json!((detector.silent_seconds * 10.0).round() / 10.0);
            detector_json["flow_ok"] = json!(state.flow_ok[detector_index]);
            detector_json["flow_label"] = flow_facts.map_or(Value::Null, |flow| flow["label"].clone());
            detector_json["channels"] = flow_facts.map_or(Value::Null, |flow| flow["channels"].clone());
            detector_json
        })
        .collect();
    json!({"detectors": detector_list, "flows": *flows})
}

/// Handles POST /api/signal-presence: one detector's settings. Gives the new GET.
///
/// Why: the face's keys and screens, LOGIC and IS-12 change one setting at a time.
pub fn post(request: &serde_json::Map<String, Value>) -> Result<Value, String> {
    let detector_number = request.get("n").and_then(Value::as_u64).filter(|detector_number| (1..=COUNT as u64).contains(detector_number)).ok_or(format!("n: 1 … {COUNT}"))? as usize;
    {
        let mut guard = lock();
        let state = &mut *guard;
        let detector_index = detector_number - 1;
        let before = state.settings[detector_index].clone();
        state.settings[detector_index].apply(&Value::Object(request.clone()))?;
        let settings = &state.settings[detector_index];
        if settings.flow != before.flow || settings.channel != before.channel {
            // a new source starts from present: its silence counts from now
            state.probes[detector_index] = Probe::default();
            state.flow_ok[detector_index] = false;
        } else {
            state.probes[detector_index].apply(settings);
        }
        if request.get("reset").and_then(Value::as_bool) == Some(true) {
            state.probes[detector_index].reset_integrated();
        }
        publish(state, detector_index);
        save(&state.settings);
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

/// The most samples (frames times channels) of one read: five seconds of 64 channels at 48 kHz.
///
/// Why: the ring length and the channel count of a flow of another program come from its header. Half of the longest
/// ring with the most channels is more memory than a computer has, and a failed allocation ends the Audio Tap.
const MOST_SAMPLES: usize = 5 * 48_000 * 64;

/// Gives where to read in the ring, and how many frames: those written since `last`, the newest ones when they are more
/// than `MOST_SAMPLES`. No frames when the reader is more than half a ring behind: it skips to the live edge.
///
/// Why: `last` can be past the end of the ring, when the writer made its flow again with a shorter one.
fn frames_to_read(last: usize, head: usize, ring_length: usize, channel_count: usize) -> (usize, usize) {
    let new_frames = (head + ring_length - last % ring_length) % ring_length;
    if new_frames > ring_length / 2 {
        return (head, 0);
    }
    let frame_count = new_frames.min(MOST_SAMPLES / channel_count.max(1));
    ((head + ring_length - frame_count) % ring_length, frame_count)
}

/// The thread: every 50 milliseconds it reads the new samples of each detector's flow and feeds its probe (which times
/// them in 10 millisecond chunks).
///
/// Why: an alarm runs whether or not somebody looks (it is not a view, it is the dead-air alarm); a detector with no
/// flow costs nothing.
fn run() {
    let now = Instant::now();
    let mut readers: Vec<Reader> = (0..COUNT).map(|_| Reader { flow: String::new(), last: None, moved: now, tick: now }).collect();
    {
        let mut state = lock();
        for detector_index in 0..COUNT {
            publish(&mut state, detector_index);
        }
    }
    loop {
        std::thread::sleep(TICK);
        if wbs_common::is_shutting_down() {
            return;
        }
        let mxl = wbs_plugin::services::mxl();
        for (detector_index, reader) in readers.iter_mut().enumerate() {
            let settings = lock().settings[detector_index].clone();
            let now = Instant::now();
            let wall = now.duration_since(reader.tick).as_secs_f64();
            reader.tick = now;
            if settings.flow.is_empty() {
                reader.flow.clear();
                reader.last = None;
                continue;
            }
            if reader.flow != settings.flow {
                reader.flow = settings.flow.clone();
                reader.last = None;
                reader.moved = now;
            }
            let (flow_facts, head) = (mxl.flow_information(&settings.flow), mxl.write_head(&settings.flow));
            let mut planar = None;
            let ok = match (&flow_facts, head) {
                (Some(facts), Some(head_now)) if facts.buffer_length > 0 => {
                    let length = facts.buffer_length;
                    if let Some(last) = reader.last {
                        let (start, frame_count) = frames_to_read(last, head_now, length, facts.channel_count);
                        if frame_count > 0 {
                            planar = Some(mxl.read_planar(&settings.flow, start, frame_count));
                            reader.moved = now;
                        }
                    } else {
                        reader.moved = now;
                    }
                    reader.last = Some(head_now);
                    true
                }
                _ => false,
            };
            let rate = flow_facts.as_ref().map_or(48_000, |facts| facts.sample_rate.max(8_000)) as f64;
            let mut guard = lock();
            let state = &mut *guard;
            if state.settings[detector_index] != settings {
                continue; // changed by a POST while we read: next tick
            }
            state.flow_ok[detector_index] = ok;
            let changed = match planar {
                Some(planar_samples) => state.probes[detector_index].feed(&settings, &planar_samples, rate),
                // no new samples: the writer stopped (or the flow is gone): silence by the wall clock
                None if !ok || now.duration_since(reader.moved) >= STALL => state.probes[detector_index].idle(&settings, wall),
                None => false,
            };
            if changed {
                publish(state, detector_index);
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
    let state = lock();
    (0..COUNT)
        .map(|detector_index| wbs_plugin::Device {
            id: format!("m458s-{}", detector_index + 1),
            label: format!("M458S {} {}", detector_index + 1, name(&state.settings[detector_index], detector_index)),
            kind: "signal-presence".into(),
            on: !state.settings[detector_index].flow.is_empty(),
            reads: if state.settings[detector_index].flow.is_empty() { vec![] } else { vec![state.settings[detector_index].flow.clone()] },
            endpoints: vec![format!("/api/signal-presence#{}", detector_index + 1)],
            // `input_places`: one input place, listed also while nothing is connected (XTM (Ward-Beck XTM console) issue 260)
            extra: json!({"input_places": 1, "dead_air": state.probes[detector_index].silence.alarm, "threshold_db": state.settings[detector_index].threshold_decibels, "hold_s": state.settings[detector_index].hold_seconds}),
            ..Default::default()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    /// One read stays small for the longest ring with the most channels, and a usual flow is read in full.
    #[test]
    fn one_read_has_a_limit() {
        let ring_length = 768_000 * 120;
        let (start, frame_count) = super::frames_to_read(0, ring_length / 2, ring_length, 1024);
        assert!(frame_count > 0 && frame_count * 1024 <= super::MOST_SAMPLES, "{frame_count} frames of 1024 channels");
        assert_eq!(start + frame_count, ring_length / 2, "the newest frames");
        assert_eq!(super::frames_to_read(479_000, 1_400, 480_000, 64), (479_000, 2_400), "past the end of the ring");
        assert_eq!(super::frames_to_read(0, 240_000, 480_000, 64), (0, 240_000), "half a ring of 64 channels");
        assert_eq!(super::frames_to_read(0, 240_001, 480_000, 2).1, 0, "too far behind");
    }

    /// The writer made its flow again with a shorter ring: the old place is past its end.
    #[test]
    fn a_shorter_ring_is_read_inside_its_length() {
        let (start, frame_count) = super::frames_to_read(400_000, 100, 4_800, 2);
        assert!(start < 4_800 && frame_count <= 2_400, "{start}, {frame_count}");
    }

    /// GET lists eight detectors with their keys.
    #[test]
    fn status_has_eight_detectors() {
        let status = super::status();
        let detectors = status["detectors"].as_array().unwrap();
        assert_eq!(detectors.len(), super::COUNT);
        for key in ["n", "flow", "threshold_db", "hold_s", "return_s", "label", "state", "dead_air", "dead_channel", "clip", "phase", "loudness", "flow_ok"] {
            assert!(detectors[0].get(key).is_some(), "{key}");
        }
        assert_eq!(detectors[7]["n"], 8);
    }

    /// The requests of the parameter registry do not look at each flow again: many GETs, one list.
    #[test]
    fn many_gets_make_one_list_of_the_flows() {
        use std::sync::atomic::{AtomicUsize, Ordering};
        use wbs_plugin::services::{self, FlowInformation};
        static LISTS: AtomicUsize = AtomicUsize::new(0);
        static FACTS: AtomicUsize = AtomicUsize::new(0);
        struct Fake;
        impl services::Mxl for Fake {
            fn flow_ids(&self) -> Vec<String> {
                LISTS.fetch_add(1, Ordering::Relaxed);
                (0..400).map(|flow_number| format!("f{flow_number}")).collect()
            }
            fn flow_information(&self, id: &str) -> Option<FlowInformation> {
                if !id.starts_with('f') {
                    return None; // a flow of this machine's own settings file
                }
                FACTS.fetch_add(1, Ordering::Relaxed);
                Some(FlowInformation { flow_id: id.into(), label: id.to_uppercase(), domain_id: String::new(), channel_count: 2, sample_rate: 48_000, quantum: 64, buffer_length: 96_000 })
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

    /// Each condition has its tally; a channel in alarm has its own too (XTM#286).
    #[test]
    fn alarms_become_tallies_for_the_flow_and_each_channel() {
        let alarms = super::Alarms { clipped_channels: vec![1], inverted_pairs: vec![4], integrated: true, ..super::Alarms::default() };
        let values = super::tally_values(3, &alarms);
        let on: Vec<&str> = values.iter().filter(|value| value.2).map(|value| value.0.as_str()).collect();
        assert_eq!(on, ["signal-presence/3/clip", "signal-presence/3/phase", "signal-presence/3/loudness", "signal-presence/3/clip/2", "signal-presence/3/phase/5"]);
        assert_eq!(values.iter().filter(|value| !value.2).count(), 2, "dead air and dead channel are set false");
    }

    /// POST refuses a detector out of range.
    #[test]
    fn post_needs_a_detector_number() {
        let object = |value: serde_json::Value| value.as_object().unwrap().clone();
        assert!(super::post(&object(serde_json::json!({"n": 9, "hold_s": 5}))).is_err());
        assert!(super::post(&object(serde_json::json!({"hold_s": 5}))).is_err());
    }
}
