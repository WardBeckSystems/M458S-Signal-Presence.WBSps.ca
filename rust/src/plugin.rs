// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The plugin of the M458S Signal Presence Indicator for the Tap host: the route /api/signal-presence, the eight
//! devices and the parameters.
//!
//! Why a separate file: the connection to the host is one job, apart from the detectors (lib.rs). The host calls `plug`.

use wbs_plugin::reply::loads_obj;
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
        (path == "/api/signal-presence").then(|| loads_obj(body).and_then(|d| crate::post(&d)).map(|v| json_reply(&v)))
    }
}

/// Registers the plugin and the parameters with the host. Why: the Tap calls this once at the start.
pub fn plug() {
    wbs_plugin::register(&PresencePlugin);
    wbs_plugin::params::declare(params());
}

/// The parameters of each detector: DEAD AIR (read only), THRESHOLD, HOLD, RETURN.
///
/// Why: LOGIC acts on DEAD AIR (a LOGIC event), IS-12 and the API card read and set the rest.
pub fn params() -> Vec<wbs_plugin::params::Param> {
    use crate::detector::{HOLD_S, RETURN_S, THRESH_DB};
    use wbs_plugin::params::Param;
    let mut out = Vec::new();
    for i in 0..crate::COUNT {
        let (n, api) = (i + 1, "/api/signal-presence");
        out.push(Param::boolean("signal-presence", format!("signal-presence/{n}/dead_air"), format!("M458S {n} · DEAD AIR")).read(api, format!("/detectors/{i}/dead_air")));
        out.push(
            Param::number("signal-presence", format!("signal-presence/{n}/threshold"), format!("M458S {n} · THRESHOLD"), THRESH_DB.0, THRESH_DB.1, "dBFS", 1.0)
                .read(api, format!("/detectors/{i}/threshold_db"))
                .write(api, format!(r#"{{"n": {n}, "threshold_db": $v}}"#)),
        );
        out.push(
            Param::number("signal-presence", format!("signal-presence/{n}/hold"), format!("M458S {n} · HOLD"), HOLD_S.0, HOLD_S.1, "s", 1.0)
                .read(api, format!("/detectors/{i}/hold_s"))
                .write(api, format!(r#"{{"n": {n}, "hold_s": $v}}"#)),
        );
        out.push(
            Param::number("signal-presence", format!("signal-presence/{n}/return"), format!("M458S {n} · RETURN"), RETURN_S.0, RETURN_S.1, "s", 0.5)
                .read(api, format!("/detectors/{i}/return_s"))
                .write(api, format!(r#"{{"n": {n}, "return_s": $v}}"#)),
        );
    }
    out
}

#[cfg(test)]
mod tests {
    use wbs_plugin::Plugin;

    /// Eight devices, m458s-1 … m458s-8.
    #[test]
    fn devices_are_the_eight_detectors() {
        let d = super::PresencePlugin.devices();
        assert_eq!(d.len(), 8);
        assert_eq!(d[0].id, "m458s-1");
        assert_eq!(d[7].id, "m458s-8");
    }

    /// Each parameter's read pointer finds a value in GET.
    #[test]
    fn every_parameter_reads_a_value() {
        let st = crate::status();
        for p in super::params() {
            let (_, ptr) = p.get.as_ref().unwrap();
            assert!(st.pointer(ptr).is_some(), "{} reads nothing at {ptr}", p.path);
        }
    }
}
