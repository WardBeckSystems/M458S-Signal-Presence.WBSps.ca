// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! All the conditions of one flow: feed it planar samples, read its alarms. Time is counted in samples (media time).

use crate::loudness::{weight, ProgrammeLoudness, Weighting};
use crate::true_peak::TruePeak;
use crate::{Detector, Hold, Settings};

/// A sample of this size or more is full scale: the largest 16-bit value.
pub const FULL_SCALE: f32 = 32767.0 / 32768.0;
/// The chunk in which the faults are timed, seconds.
const CHUNK_SECONDS: f64 = 0.01;
/// The blocks of the phase correlation window: 4 × 100 milliseconds.
const PHASE_BLOCKS: usize = 4;
/// Integrated loudness is judged after this many gating blocks (3 s of programme): the first words are no programme.
const INTEGRATED_JUDGED_AFTER: u64 = 30;

/// What is in alarm now. Channels are counted from 0; a pair is named by its first channel.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Alarms {
    pub dead_air: bool,
    pub dead_channels: Vec<usize>,
    pub clipped_channels: Vec<usize>,
    pub inverted_pairs: Vec<usize>,
    pub short_term: bool,
    pub integrated: bool,
}

/// The state of one channel.
#[derive(Clone, Debug)]
struct Channel {
    true_peak: TruePeak,
    full_scale_run: u32,
    weighting: Weighting,
    weighted_square_sum: f64,
    clip: Hold,
    dead: Hold,
}

/// The state of one stereo pair.
#[derive(Clone, Debug, Default)]
struct Pair {
    first: usize,
    /// the sums of the block being filled: left × right, left × left, right × right
    sums: [f64; 3],
    /// the sums of the last full blocks, oldest first
    window: std::collections::VecDeque<[f64; 3]>,
    correlation: Option<f64>,
    hold: Hold,
}

/// The detectors of one flow.
#[derive(Clone, Debug, Default)]
pub struct Probe {
    /// silence: dead air over the channels watched
    pub silence: Detector,
    channels: Vec<Channel>,
    pairs: Vec<Pair>,
    rate: f64,
    block_frames: usize,
    programme: ProgrammeLoudness,
    short_term: Hold,
    integrated: Hold,
    /// the peak of each channel in the last chunk. Why kept: an audio thread feeds a probe too, and allocates nothing
    peaks: Vec<f32>,
    /// the highest true peak of the last chunk (linear), while clipping is on
    pub true_peak: f32,
}

impl Probe {
    /// Sets up the state for a flow of `channel_count` channels at `rate` hertz. The alarms of silence stay.
    fn shape(&mut self, channel_count: usize, rate: f64) {
        if self.channels.len() == channel_count && self.rate == rate {
            return;
        }
        let silence = std::mem::take(&mut self.silence);
        let channel = Channel { true_peak: TruePeak::default(), full_scale_run: 0, weighting: Weighting::new(rate), weighted_square_sum: 0.0, clip: Hold::default(), dead: Hold::default() };
        // 5.1 (L R C LFE Ls Rs): the centre and the LFE (Low-Frequency Effects) are no stereo pair
        let pairs = (0..channel_count / 2).map(|pair_index| pair_index * 2).filter(|&first| !(channel_count == 6 && first == 2));
        *self = Probe { silence, channels: vec![channel; channel_count], pairs: pairs.map(|first| Pair { first, ..Pair::default() }).collect(), rate, ..Probe::default() };
    }

    /// Takes planar samples (`planar`, one slice a channel) at `rate` hertz. Gives true when an alarm changed.
    pub fn feed(&mut self, settings: &Settings, planar: &[Vec<f32>], rate: f64) -> bool {
        self.shape(planar.len(), rate);
        let frame_count = planar.iter().map(Vec::len).min().unwrap_or(0);
        let chunk = ((rate * CHUNK_SECONDS) as usize).max(1);
        let block_length = ((rate / 10.0).round() as usize).max(1);
        let mut changed = self.apply(settings);
        let mut at = 0;
        while at < frame_count {
            // a chunk never crosses a 100 millisecond block, so each block has its exact length
            let end = (at + chunk).min(frame_count).min(at + block_length - self.block_frames);
            let seconds = (end - at) as f64 / rate;
            changed |= self.chunk(settings, planar, at, end, seconds);
            self.block_frames += end - at;
            if self.block_frames >= block_length {
                self.block(settings, block_length);
                self.block_frames = 0;
            }
            at = end;
        }
        changed
    }

    /// Times one chunk.
    fn chunk(&mut self, settings: &Settings, planar: &[Vec<f32>], at: usize, end: usize, seconds: f64) -> bool {
        let watched = |channel_index: usize| settings.channel.is_none_or(|picked| picked == channel_index);
        self.peaks.clear();
        self.peaks.extend(planar.iter().map(|samples| samples[at..end].iter().fold(0f32, |highest, sample| highest.max(sample.abs()))));
        let watched_peak = self.peaks.iter().enumerate().filter(|(channel_index, _)| watched(*channel_index)).fold(0f32, |highest, (_, &peak)| highest.max(peak));
        let mut changed = self.silence.step(settings, watched_peak, seconds);
        let ceiling = 10f64.powf(settings.clip_ceiling_decibels / 20.0) as f32;
        let loud = settings.short_term_on || settings.integrated_on;
        let any_signal = self.peaks.iter().any(|&peak| peak > settings.threshold());
        self.true_peak = 0.0;
        for (channel_index, channel) in self.channels.iter_mut().enumerate() {
            let samples = &planar[channel_index][at..end];
            if settings.clip_on {
                let mut clipped = false;
                let mut highest = 0f32;
                for &sample in samples {
                    channel.full_scale_run = if sample.abs() >= FULL_SCALE { channel.full_scale_run.saturating_add(1) } else { 0 };
                    clipped |= channel.full_scale_run as f64 >= settings.clip_samples.round();
                    highest = highest.max(channel.true_peak.step(if sample.is_finite() { sample } else { 0.0 }));
                }
                if watched(channel_index) {
                    self.true_peak = self.true_peak.max(highest);
                    changed |= channel.clip.step(clipped || highest > ceiling, seconds, settings.clip_hold_seconds, settings.clip_return_seconds);
                }
            }
            // a pause of the whole flow is dead air, not a dead channel: the dead channel timers stand still
            if settings.dead_channel_on && settings.channel.is_none() && any_signal {
                changed |= channel.dead.step(self.peaks[channel_index] <= settings.threshold(), seconds, settings.hold_seconds, settings.return_seconds);
            }
            if loud && watched(channel_index) {
                for &sample in samples {
                    let weighted = channel.weighting.step(if sample.is_finite() { sample as f64 } else { 0.0 });
                    channel.weighted_square_sum += weighted * weighted;
                }
            }
        }
        if settings.phase_on {
            for pair in &mut self.pairs {
                for (&left, &right) in planar[pair.first][at..end].iter().zip(&planar[pair.first + 1][at..end]) {
                    let (left, right) = (left as f64, right as f64);
                    if left.is_finite() && right.is_finite() {
                        pair.sums = [pair.sums[0] + left * right, pair.sums[1] + left * left, pair.sums[2] + right * right];
                    }
                }
                let inverted = pair.correlation.is_some_and(|correlation| correlation < settings.phase_correlation);
                changed |= pair.hold.step(inverted, seconds, settings.phase_hold_seconds, settings.phase_return_seconds);
            }
        }
        if settings.short_term_on {
            // silence is not a loudness fault: it has its own condition
            let outside = self.programme.short_term().is_some_and(|loudness| loudness > crate::loudness::ABSOLUTE_GATE && !(settings.short_term_minimum..=settings.short_term_maximum).contains(&loudness));
            changed |= self.short_term.step(outside, seconds, settings.loudness_hold_seconds, settings.loudness_return_seconds);
        }
        if settings.integrated_on {
            let outside = self.integrated_loudness().filter(|_| self.programme.gating_blocks() >= INTEGRATED_JUDGED_AFTER).is_some_and(|loudness| !(settings.integrated_minimum..=settings.integrated_maximum).contains(&loudness));
            changed |= self.integrated.step(outside, seconds, settings.loudness_hold_seconds, settings.loudness_return_seconds);
        }
        changed
    }

    /// Closes a 100 millisecond block: the phase correlation and the loudness windows move on.
    fn block(&mut self, settings: &Settings, block_length: usize) {
        // a pair with a side under the silence threshold has no phase (mean square against the threshold's square)
        let floor = (settings.threshold() as f64).powi(2) / 2.0 * (PHASE_BLOCKS * block_length) as f64;
        for pair in &mut self.pairs {
            pair.window.push_back(std::mem::take(&mut pair.sums));
            if pair.window.len() > PHASE_BLOCKS {
                pair.window.pop_front();
            }
            let [product, left, right] = pair.window.iter().fold([0.0; 3], |total, sums| [total[0] + sums[0], total[1] + sums[1], total[2] + sums[2]]);
            pair.correlation = (pair.window.len() == PHASE_BLOCKS && left > floor && right > floor).then(|| (product / (left * right).sqrt()).clamp(-1.0, 1.0));
        }
        let channel_count = self.channels.len();
        let mut mean_square = 0.0;
        for (channel_index, channel) in self.channels.iter_mut().enumerate() {
            let channel_weight = if settings.channel.is_some() { 1.0 } else { weight(channel_index, channel_count) };
            mean_square += channel_weight * std::mem::take(&mut channel.weighted_square_sum) / block_length as f64;
        }
        if settings.short_term_on || settings.integrated_on {
            self.programme.block(mean_square);
        }
    }

    /// Clears the alarms of the conditions that are off. Gives true when one was in alarm.
    ///
    /// Why: a condition switched off must not keep its lamp and tally.
    pub fn apply(&mut self, settings: &Settings) -> bool {
        let mut changed = false;
        for channel in &mut self.channels {
            if !settings.clip_on {
                changed |= channel.clip.clear();
            }
            if !settings.dead_channel_on || settings.channel.is_some() {
                changed |= channel.dead.clear();
            }
        }
        if !settings.phase_on {
            for pair in &mut self.pairs {
                pair.window.clear();
                pair.correlation = None;
                changed |= pair.hold.clear();
            }
        }
        if !settings.short_term_on {
            changed |= self.short_term.clear();
        }
        if !settings.integrated_on {
            changed |= self.integrated.clear();
        }
        changed
    }

    /// Takes `seconds` without a sample (the writer stopped, or the flow is gone). Gives true when an alarm changed.
    ///
    /// Why: that is silence by the wall clock; nothing clips or is out of phase, and the integrated loudness stands.
    pub fn idle(&mut self, settings: &Settings, seconds: f64) -> bool {
        let mut changed = self.apply(settings) | self.silence.step(settings, 0.0, seconds);
        self.true_peak = 0.0;
        for channel in &mut self.channels {
            channel.full_scale_run = 0;
            changed |= channel.clip.step(false, seconds, settings.clip_hold_seconds, settings.clip_return_seconds);
        }
        for pair in &mut self.pairs {
            pair.window.clear();
            pair.correlation = None;
            changed |= pair.hold.step(false, seconds, settings.phase_hold_seconds, settings.phase_return_seconds);
        }
        self.programme.stop();
        changed |= self.short_term.step(false, seconds, settings.loudness_hold_seconds, settings.loudness_return_seconds);
        changed
    }

    /// Starts the integrated measurement again (a new programme).
    pub fn reset_integrated(&mut self) -> bool {
        self.programme = ProgrammeLoudness::default();
        self.integrated.clear()
    }

    /// Short-term loudness, LUFS (Loudness Units relative to Full Scale); None while off or in the first 3 s.
    pub fn short_term_loudness(&self) -> Option<f64> {
        self.programme.short_term()
    }

    /// Integrated loudness, LUFS; None while off or before programme.
    pub fn integrated_loudness(&self) -> Option<f64> {
        self.programme.integrated()
    }

    /// The lowest phase correlation of the pairs, −1 … +1; None with no pair that has signal on both sides.
    pub fn correlation(&self) -> Option<f64> {
        self.pairs.iter().filter_map(|pair| pair.correlation).reduce(f64::min)
    }

    /// Tells if a channel is in the clipping alarm. Why: an audio thread asks it with no list to make.
    pub fn is_clipped(&self) -> bool {
        self.channels.iter().any(|channel| channel.clip.alarm)
    }

    /// Tells if a pair is in the phase alarm. Why: as `is_clipped`.
    pub fn is_inverted(&self) -> bool {
        self.pairs.iter().any(|pair| pair.hold.alarm)
    }

    /// What is in alarm now.
    pub fn alarms(&self) -> Alarms {
        let channels_where = |test: fn(&Channel) -> bool| self.channels.iter().enumerate().filter(|(_, channel)| test(channel)).map(|(channel_index, _)| channel_index).collect();
        Alarms {
            dead_air: self.silence.alarm,
            dead_channels: channels_where(|channel| channel.dead.alarm),
            clipped_channels: channels_where(|channel| channel.clip.alarm),
            inverted_pairs: self.pairs.iter().filter(|pair| pair.hold.alarm).map(|pair| pair.first).collect(),
            short_term: self.short_term.alarm,
            integrated: self.integrated.alarm,
        }
    }
}
