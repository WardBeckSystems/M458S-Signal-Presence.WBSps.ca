// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Loudness to ITU-R BS.1770 with the time windows of EBU (European Broadcasting Union) Tech 3341: short-term (3 s, no
//! gate) and integrated (400 millisecond blocks every 100 milliseconds; absolute gate −70 LUFS (Loudness Units relative
//! to Full Scale), relative gate 10 LU under the mean of the blocks that pass it).
//!
//! The gating blocks go into a histogram of 0.1 LU bins, so a programme of any length takes the same memory.

use std::collections::VecDeque;

/// Short-term window in 100 millisecond blocks (3 s).
pub const SHORT_TERM_BLOCKS: usize = 30;
/// One gating block of the integrated loudness in 100 millisecond blocks (400 milliseconds).
const GATING_BLOCKS: usize = 4;
/// The absolute gate, LUFS: silence under it is not programme.
pub const ABSOLUTE_GATE: f64 = -70.0;
/// Histogram bins: 0.1 LU from the absolute gate to +10 LUFS.
const BINS: usize = 800;

/// Loudness in LUFS of a weighted mean square.
pub fn loudness_of(mean_square: f64) -> f64 {
    -0.691 + 10.0 * mean_square.log10()
}

/// The weight of channel `channel` of `channel_count` (BS.1770 table 3): 5.1 = L R C LFE (Low-Frequency Effects) Ls Rs,
/// the LFE left out, the surrounds +1.5 decibels.
pub fn weight(channel: usize, channel_count: usize) -> f64 {
    match (channel_count, channel) {
        (6, 3) => 0.0,
        (6, 4 | 5) => 1.41,
        _ => 1.0,
    }
}

/// One biquad (direct form I). Why: the K-weighting is two of them.
#[derive(Clone, Copy, Debug, Default)]
struct Biquad {
    feedforward: [f64; 3],
    feedback: [f64; 2],
    input_history: [f64; 2],
    output_history: [f64; 2],
}

impl Biquad {
    fn step(&mut self, input: f64) -> f64 {
        let output = self.feedforward[0] * input + self.feedforward[1] * self.input_history[0] + self.feedforward[2] * self.input_history[1]
            - self.feedback[0] * self.output_history[0]
            - self.feedback[1] * self.output_history[1];
        self.input_history = [input, self.input_history[0]];
        self.output_history = [output, self.output_history[0]];
        output
    }
}

/// The K-weighting of one channel at any sample rate: a high shelf, then a high-pass.
#[derive(Clone, Copy, Debug)]
pub struct Weighting([Biquad; 2]);

impl Weighting {
    /// The filters for `rate` hertz: the 48 kHz filters of BS.1770, moved by the bilinear transform with prewarping.
    pub fn new(rate: f64) -> Weighting {
        let (shelf_frequency, shelf_gain_decibels, shelf_quality_factor) = (1681.974450955533, 3.999843853973347, 0.7071752369554196);
        let prewarped = (std::f64::consts::PI * shelf_frequency / rate).tan();
        let high_gain = 10f64.powf(shelf_gain_decibels / 20.0);
        let band_gain = high_gain.powf(0.4996667741545416);
        let normaliser = 1.0 + prewarped / shelf_quality_factor + prewarped * prewarped;
        let shelf = Biquad {
            feedforward: [
                (high_gain + band_gain * prewarped / shelf_quality_factor + prewarped * prewarped) / normaliser,
                2.0 * (prewarped * prewarped - high_gain) / normaliser,
                (high_gain - band_gain * prewarped / shelf_quality_factor + prewarped * prewarped) / normaliser,
            ],
            feedback: [2.0 * (prewarped * prewarped - 1.0) / normaliser, (1.0 - prewarped / shelf_quality_factor + prewarped * prewarped) / normaliser],
            ..Biquad::default()
        };
        let (high_pass_frequency, high_pass_quality_factor) = (38.13547087602444, 0.5003270373238773);
        let prewarped = (std::f64::consts::PI * high_pass_frequency / rate).tan();
        let normaliser = 1.0 + prewarped / high_pass_quality_factor + prewarped * prewarped;
        let high_pass = Biquad {
            feedforward: [1.0, -2.0, 1.0],
            feedback: [2.0 * (prewarped * prewarped - 1.0) / normaliser, (1.0 - prewarped / high_pass_quality_factor + prewarped * prewarped) / normaliser],
            ..Biquad::default()
        };
        Weighting([shelf, high_pass])
    }

    /// The K-weighted sample.
    #[inline]
    pub fn step(&mut self, sample: f64) -> f64 {
        let shelved = self.0[0].step(sample);
        self.0[1].step(shelved)
    }
}

/// The short-term and integrated loudness of one programme, fed with the weighted mean square of each 100 milliseconds.
#[derive(Clone, Debug)]
pub struct ProgrammeLoudness {
    recent: VecDeque<f64>,
    counts: Vec<u64>,
    sums: Vec<f64>,
}

impl Default for ProgrammeLoudness {
    fn default() -> ProgrammeLoudness {
        ProgrammeLoudness { recent: VecDeque::new(), counts: vec![0; BINS], sums: vec![0.0; BINS] }
    }
}

impl ProgrammeLoudness {
    /// Takes the next 100 milliseconds (the sum over the channels of weight × mean square of the weighted samples).
    pub fn block(&mut self, mean_square: f64) {
        self.recent.push_back(mean_square);
        if self.recent.len() > SHORT_TERM_BLOCKS {
            self.recent.pop_front();
        }
        if self.recent.len() >= GATING_BLOCKS {
            let gating = self.recent.iter().rev().take(GATING_BLOCKS).sum::<f64>() / GATING_BLOCKS as f64;
            let loudness = loudness_of(gating);
            if loudness > ABSOLUTE_GATE {
                let bin = (((loudness - ABSOLUTE_GATE) * 10.0) as usize).min(BINS - 1);
                self.counts[bin] += 1;
                self.sums[bin] += gating;
            }
        }
    }

    /// Short-term loudness, LUFS; None until 3 s are full.
    pub fn short_term(&self) -> Option<f64> {
        (self.recent.len() == SHORT_TERM_BLOCKS).then(|| loudness_of(self.recent.iter().sum::<f64>() / SHORT_TERM_BLOCKS as f64))
    }

    /// The gating blocks that passed the absolute gate.
    pub fn gating_blocks(&self) -> u64 {
        self.counts.iter().sum()
    }

    /// Integrated loudness, LUFS; None before the first block over the absolute gate.
    pub fn integrated(&self) -> Option<f64> {
        let mean_from = |first: usize| {
            let count: u64 = self.counts[first..].iter().sum();
            (count > 0).then(|| loudness_of(self.sums[first..].iter().sum::<f64>() / count as f64))
        };
        let relative_gate = mean_from(0)? - 10.0;
        mean_from((((relative_gate - ABSOLUTE_GATE) * 10.0).ceil().max(0.0) as usize).min(BINS - 1))
    }

    /// Starts the short-term window again (the flow stopped). The integrated measurement stays.
    pub fn stop(&mut self) {
        self.recent.clear();
    }
}
