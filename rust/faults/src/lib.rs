// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The audio fault detectors of the M458S Signal Presence Indicator: silence, dead channel, clipping, phase inversion
//! and loudness limit violations, each with a threshold, a HOLD before the alarm and a RETURN before it clears.
//!
//! Why a crate of its own: the XTM (Ward-Beck XTM console) issues XTM#286 (the probe alarms) and XTM#269 (the automatic
//! changeover) need the same detectors. It has no thread, no flow and no host: give samples to a `Probe`.

mod hold;
pub mod loudness;
pub mod matched;
mod probe;
mod settings;
mod silence;
pub mod true_peak;

pub use hold::Hold;
pub use probe::{Alarms, Probe, FULL_SCALE};
pub use settings::*;
pub use silence::Detector;
