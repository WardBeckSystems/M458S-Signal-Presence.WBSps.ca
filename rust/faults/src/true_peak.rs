// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! True peak in decibels true peak, ITU-R BS.1770-4 Annex 2: 4× oversampling with the standard's 48-tap
//! polyphase interpolator. The same table as the MXL (Media eXchange Layer) DOMAIN EXPLORER's meter.
//!
//! Why: the sample peak under-reads inter-sample overs by up to about 3 decibels.

/// Taps of each of the four phases.
const TAPS: usize = 12;

/// Phases 0 and 1 of the standard's table; phases 3 and 2 are the same taps in reverse order.
const PHASES: [[f64; TAPS]; 2] = [
    [
        0.0017089843750, 0.0109863281250, -0.0196533203125, 0.0332031250000, -0.0594482421875, 0.1373291015625,
        0.9721679687500, -0.1022949218750, 0.0476074218750, -0.0266113281250, 0.0148925781250, -0.0083007812500,
    ],
    [
        -0.0291748046875, 0.0292968750000, -0.0517578125000, 0.0891113281250, -0.1665039062500, 0.4650878906250,
        0.7797851562500, -0.2003173828125, 0.1015625000000, -0.0582275390625, 0.0330810546875, -0.0189208984375,
    ],
];

/// The interpolator of one channel: its last 12 samples. Why: an over across a block edge is found too.
#[derive(Clone, Copy, Debug, Default)]
pub struct TruePeak {
    history: [f64; TAPS],
}

impl TruePeak {
    /// Takes one sample and gives its true peak magnitude (linear).
    #[inline]
    pub fn step(&mut self, sample: f32) -> f32 {
        self.history.copy_within(0..TAPS - 1, 1);
        self.history[0] = sample as f64;
        let mut largest = (sample as f64).abs();
        for phase in &PHASES {
            let (mut forward, mut mirrored) = (0.0, 0.0);
            for tap in 0..TAPS {
                forward += phase[tap] * self.history[tap];
                mirrored += phase[TAPS - 1 - tap] * self.history[tap];
            }
            largest = largest.max(forward.abs()).max(mirrored.abs());
        }
        largest as f32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A quarter-rate sine at 45 degrees has its samples at 0 dBFS (decibels relative to full scale) and its crest at
    /// +3.01 decibels true peak.
    #[test]
    fn a_quarter_rate_sine_reads_plus_3_decibels_true_peak() {
        let mut interpolator = TruePeak::default();
        let mut largest = 0f32;
        for frame in 0..4800 {
            let angle = std::f64::consts::FRAC_PI_2 * frame as f64 + std::f64::consts::FRAC_PI_4;
            let true_peak = interpolator.step((2f64.sqrt() * angle.sin()) as f32);
            if frame > TAPS {
                largest = largest.max(true_peak);
            }
        }
        assert!((20.0 * (largest as f64).log10() - 3.0).abs() < 0.1, "{largest}");
    }
}
