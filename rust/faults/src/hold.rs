// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! The HOLD and RETURN of one condition.

/// The state of one condition: the alarm comes after the fault lasted HOLD, and clears after RETURN without it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hold {
    faulty_seconds: f64,
    healthy_seconds: f64,
    /// true from HOLD seconds of fault until RETURN seconds without it
    pub alarm: bool,
}

impl Hold {
    /// Takes `seconds` of signal that had the fault or not. Gives true when the alarm changed.
    ///
    /// Why: every condition but silence (which keeps its own counters for the face) is timed here.
    pub fn step(&mut self, faulty: bool, seconds: f64, hold_seconds: f64, return_seconds: f64) -> bool {
        let was = self.alarm;
        if faulty {
            self.faulty_seconds += seconds;
            self.healthy_seconds = 0.0;
            self.alarm |= self.faulty_seconds >= hold_seconds - 1e-9;
        } else {
            self.healthy_seconds += seconds;
            self.faulty_seconds = 0.0;
            self.alarm &= self.healthy_seconds < return_seconds - 1e-9;
        }
        was != self.alarm
    }

    /// Forgets the fault and the alarm (the condition was switched off). Gives true when there was an alarm.
    pub fn clear(&mut self) -> bool {
        std::mem::take(self).alarm
    }
}
