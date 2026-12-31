// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The plugin of the M458S Signal Presence Indicator for the Tap host: the route /api/signal-presence, the eight
//! devices and the parameters.
//!
//! Why a separate file: the connection to the host is one job, apart from the detectors (lib.rs). The host calls `plug`.

use wbs_plugin::reply::loads_object;
use wbs_plugin::{json_reply, Plugin, RouteResult};

/// The plugin. Why: the host finds the routes, the devices and the start through the `Plugin` trait.
struct PresencePlugin;

impl Plugin for PresencePlugin {
    wbs_plugin::endpoints!();
    fn name(&self) -> &'static str {
        "signal-presence"
    }
    fn devices(&self) -> Vec<wbs_plugin::Device> {
        crate::devices()
    }
    fn start(&self) {
        crate::start();
    }
    fn get(&self, path: &str, _query: &str) -> Option<RouteResult> {
        (path == "/api/signal-presence").then(|| Ok(json_reply(&crate::status())))
    }
    fn post(&self, path: &str, body: &str) -> Option<RouteResult> {
        (path == "/api/signal-presence").then(|| loads_object(body).and_then(|request| crate::post(&request)).map(|reply| json_reply(&reply)))
    }
}

/// Registers the plugin and the parameters with the host. Why: the Tap calls this once at the start.
pub fn plug() {
    wbs_plugin::register(&PresencePlugin);
    wbs_plugin::params::declare(params());
}

/// The parameters of each detector: the alarms (read only) and the settings of each condition.
///
/// Why: LOGIC acts on DEAD AIR (a LOGIC event), IS-12 and the API (Application Programming Interface) card read and set the rest.
pub fn params() -> Vec<wbs_plugin::params::Parameter> {
    use crate::detectors::*;
    use wbs_plugin::params::Parameter;
    let mut parameters = Vec::new();
    for detector_index in 0..crate::COUNT {
        let (detector_number, api) = (detector_index + 1, "/api/signal-presence");
        parameters.push(Parameter::boolean("signal-presence", format!("signal-presence/{detector_number}/dead_air"), format!("M458S {detector_number} · DEAD AIR")).read(api, format!("/detectors/{detector_index}/dead_air")));
        parameters.push(
            Parameter::number("signal-presence", format!("signal-presence/{detector_number}/threshold"), format!("M458S {detector_number} · THRESHOLD"), THRESHOLD_DECIBELS.0, THRESHOLD_DECIBELS.1, "dBFS", 1.0)
                .read(api, format!("/detectors/{detector_index}/threshold_db"))
                .write(api, format!(r#"{{"n": {detector_number}, "threshold_db": $v}}"#)),
        );
        parameters.push(
            Parameter::number("signal-presence", format!("signal-presence/{detector_number}/hold"), format!("M458S {detector_number} · HOLD"), HOLD_SECONDS.0, HOLD_SECONDS.1, "s", 1.0)
                .read(api, format!("/detectors/{detector_index}/hold_s"))
                .write(api, format!(r#"{{"n": {detector_number}, "hold_s": $v}}"#)),
        );
        parameters.push(
            Parameter::number("signal-presence", format!("signal-presence/{detector_number}/return"), format!("M458S {detector_number} · RETURN"), RETURN_SECONDS.0, RETURN_SECONDS.1, "s", 0.5)
                .read(api, format!("/detectors/{detector_index}/return_s"))
                .write(api, format!(r#"{{"n": {detector_number}, "return_s": $v}}"#)),
        );
        let path = |name: &str| format!("signal-presence/{detector_number}/{name}");
        let label = |title: &str| format!("M458S {detector_number} · {title}");
        let pointer = |key: &str| format!("/detectors/{detector_index}/{key}");
        let body = |key: &str| format!(r#"{{"n": {detector_number}, "{key}": $v}}"#);
        for (name, title) in [("dead_channel", "DEAD CHANNEL"), ("clip", "CLIP"), ("phase", "PHASE"), ("loudness", "LOUDNESS")] {
            parameters.push(Parameter::boolean("signal-presence", path(name), label(title)).read(api, pointer(name)));
        }
        for (key, title) in [("dead_channel_on", "DEAD CHANNEL ON"), ("clip_on", "CLIP ON"), ("phase_on", "PHASE ON"), ("short_term_on", "SHORT-TERM ON"), ("integrated_on", "INTEGRATED ON")] {
            parameters.push(Parameter::boolean("signal-presence", path(key), label(title)).read(api, pointer(key)).write(api, body(key)));
        }
        // (key and last word of the path, title, range, unit, step)
        for (name, key, title, (lowest, highest), unit, step) in [
            ("clip_ceiling", "clip_ceiling_decibels", "CLIP CEILING", CLIP_CEILING_DECIBELS, "dBTP", 0.1),
            ("clip_samples", "clip_samples", "CLIP SAMPLES", CLIP_SAMPLES, "samples", 1.0),
            ("clip_hold", "clip_hold_seconds", "CLIP HOLD", CLIP_HOLD_SECONDS, "s", 0.5),
            ("clip_return", "clip_return_seconds", "CLIP RETURN", RETURN_SECONDS, "s", 0.5),
            ("phase_correlation", "phase_correlation", "PHASE CORRELATION", PHASE_CORRELATION, "", 0.05),
            ("phase_hold", "phase_hold_seconds", "PHASE HOLD", FAULT_HOLD_SECONDS, "s", 0.5),
            ("phase_return", "phase_return_seconds", "PHASE RETURN", RETURN_SECONDS, "s", 0.5),
            ("short_term_minimum", "short_term_minimum", "SHORT-TERM MINIMUM", LOUDNESS_LIMIT, "LUFS", 0.5),
            ("short_term_maximum", "short_term_maximum", "SHORT-TERM MAXIMUM", LOUDNESS_LIMIT, "LUFS", 0.5),
            ("integrated_minimum", "integrated_minimum", "INTEGRATED MINIMUM", LOUDNESS_LIMIT, "LUFS", 0.5),
            ("integrated_maximum", "integrated_maximum", "INTEGRATED MAXIMUM", LOUDNESS_LIMIT, "LUFS", 0.5),
            ("loudness_hold", "loudness_hold_seconds", "LOUDNESS HOLD", FAULT_HOLD_SECONDS, "s", 0.5),
            ("loudness_return", "loudness_return_seconds", "LOUDNESS RETURN", RETURN_SECONDS, "s", 0.5),
        ] {
            parameters.push(Parameter::number("signal-presence", path(name), label(title), lowest, highest, unit, step).read(api, pointer(key)).write(api, body(key)));
        }
    }
    parameters
}

#[cfg(test)]
mod tests {
    use wbs_plugin::Plugin;

    /// Eight devices, m458s-1 … m458s-8.
    #[test]
    fn devices_are_the_eight_detectors() {
        let devices = super::PresencePlugin.devices();
        assert_eq!(devices.len(), 8);
        assert_eq!(devices[0].id, "m458s-1");
        assert_eq!(devices[7].id, "m458s-8");
    }

    /// Each parameter's read pointer finds a value in GET.
    #[test]
    fn every_parameter_reads_a_value() {
        let status = crate::status();
        for parameter in super::params() {
            let (_, pointer) = parameter.get.as_ref().unwrap();
            assert!(status.pointer(pointer).is_some(), "{} reads nothing at {pointer}", parameter.path);
        }
    }
}
