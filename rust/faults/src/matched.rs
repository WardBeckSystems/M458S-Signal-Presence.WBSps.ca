// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Loudness-matched playing: how loud a file is as it is played, and the gain that brings it to a wanted loudness.
//!
//! - The measurement is ITU-R BS.1770 with the gates of EBU (European Broadcasting Union) Tech 3341 (loudness.rs), and
//!   the true peak of BS.1770 annex 2 (true_peak.rs).
//! - The gain is for the player alone. Nothing here writes a file.
//! - There is no limiter. A gain that makes a file louder stops where its true peak reaches the ceiling, so such a file
//!   plays under the target. A gain that makes a file quieter is never held.
//! - Files that are compared must all play at one loudness. `common_loudness` gives the highest that each can reach.
//! - A file that could not be measured has no levels, and the reason. It is never given a gain.
//!
//! Why here: every player that matches its files measures them the same way. Used by: the carts (Cart-Library), the A/V
//! player (Ward-Beck-Audio-Tap apps/x-player) and the stored profiles (Ward-Beck-Audio-Tap utils/audio-profile).

use crate::loudness::{ProgrammeLoudness, Weighting};
use crate::true_peak::TruePeak;

/// The loudness that a matched file plays at, LUFS (Loudness Units relative to Full Scale): that of EBU R 128.
pub const TARGET_LOUDNESS: f64 = -23.0;
/// The highest true peak that a gain may bring a file to, decibels true peak: that of EBU R 128.
pub const TRUE_PEAK_CEILING: f64 = -1.0;

/// Why a file has no levels.
pub const TOO_SHORT: &str = "shorter than 0.4 seconds";
pub const SILENT: &str = "nothing over -70 LUFS";

/// What was measured of one file, as it is played.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Levels {
    /// The integrated loudness, LUFS.
    pub loudness: f64,
    /// The highest true peak of its channels, decibels.
    pub true_peak: f64,
}

/// How a matched file plays.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Match {
    pub gain_decibels: f64,
    /// The loudness that the file then plays at, LUFS.
    pub loudness: f64,
    /// True when the file plays under the wanted loudness, because its true peak is at the ceiling.
    pub held_by_peak: bool,
}

impl Levels {
    /// Gives the gain that brings the file to `wanted` LUFS, or as near under it as its true peak allows.
    pub fn matched_to(&self, wanted: f64) -> Match {
        let gain = wanted - self.loudness;
        let room = (TRUE_PEAK_CEILING - self.true_peak).max(0.0);
        let gain_decibels = gain.min(room);
        Match { gain_decibels, loudness: self.loudness + gain_decibels, held_by_peak: gain > room }
    }
}

/// Gives the loudness at which files that are compared all play: `wanted`, or the lower one that the file with the
/// least room under the true peak ceiling can reach.
pub fn common_loudness(files: impl IntoIterator<Item = Levels>, wanted: f64) -> f64 {
    files.into_iter().map(|levels| levels.matched_to(wanted).loudness).fold(wanted, f64::min)
}

/// Measures stereo audio of `frame_count` frames at `rate` hertz. `sample` gives the sample at a place of the
/// interleaved audio, exactly as the player plays it. A sample that is no number counts as zero.
///
/// It reads the whole file, so do not call it on an audio thread. An error is the reason why there are no levels.
pub fn measure_stereo(frame_count: usize, rate: u32, sample: impl Fn(usize) -> f64) -> Result<Levels, &'static str> {
    let block_frames = rate as usize / 10;
    let mut channels = [(); 2].map(|()| (Weighting::new(f64::from(rate)), TruePeak::default()));
    let mut programme = ProgrammeLoudness::default();
    let (mut largest, mut sum) = (0.0f32, 0.0);
    for frame in 0..frame_count {
        for (side, (weighting, interpolator)) in channels.iter_mut().enumerate() {
            let value = Some(sample(frame * 2 + side)).filter(|value| value.is_finite()).unwrap_or(0.0);
            largest = largest.max(interpolator.step(value as f32));
            sum += weighting.step(value).powi(2);
        }
        if (frame + 1) % block_frames == 0 {
            programme.block(sum / block_frames as f64);
            sum = 0.0;
        }
    }
    let loudness = programme.integrated().ok_or(if frame_count < block_frames * 4 { TOO_SHORT } else { SILENT })?;
    Ok(Levels { loudness, true_peak: 20.0 * f64::from(largest).log10() })
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    /// Four seconds of a 997 hertz sine in both channels, with its peak at `decibels` under full scale.
    fn sine(decibels: f64) -> Vec<f64> {
        let amplitude = 10f64.powf(decibels / 20.0);
        (0..RATE * 4).flat_map(|frame| [amplitude * (std::f64::consts::TAU * 997.0 * f64::from(frame) / f64::from(RATE)).sin(); 2]).collect()
    }

    fn measured(samples: &[f64]) -> Result<Levels, &'static str> {
        measure_stereo(samples.len() / 2, RATE, |place| samples[place])
    }

    /// EBU Tech 3341: a stereo 997 hertz sine at -23 dBFS (decibels relative to full scale) reads -23 LUFS, so a sine at
    /// another level reads its peak.
    #[test]
    fn a_sine_reads_its_level_and_is_brought_to_the_target() {
        for decibels in [-24.5, -23.0, -6.0] {
            let levels = measured(&sine(decibels)).unwrap();
            assert!((levels.loudness - decibels).abs() < 0.1 && (levels.true_peak - decibels).abs() < 0.1, "{decibels}: {levels:?}");
            let matched = levels.matched_to(TARGET_LOUDNESS);
            assert!((matched.loudness - TARGET_LOUDNESS).abs() < 1e-9 && !matched.held_by_peak, "{decibels}: {matched:?}");
        }
    }

    /// The samples of a quarter-rate sine at 45 degrees are 3 decibels under its crest: the true peak holds the gain
    /// where the sample peak would let it go on.
    #[test]
    fn a_gain_stops_where_the_true_peak_reaches_the_ceiling() {
        let mut samples = sine(-40.0);
        for frame in 0..4_800 {
            let crest = 0.5 * (std::f64::consts::FRAC_PI_2 * f64::from(frame) + std::f64::consts::FRAC_PI_4).sin();
            samples[frame as usize * 2] = crest;
        }
        let sample_peak = 20.0 * samples.iter().fold(0.0f64, |peak, sample| peak.max(sample.abs())).log10();
        let levels = measured(&samples).unwrap();
        assert!(levels.true_peak > sample_peak + 2.5, "{levels:?} against {sample_peak}");
        let matched = Levels { loudness: -40.0, ..levels }.matched_to(TARGET_LOUDNESS);
        assert!(matched.held_by_peak && (levels.true_peak + matched.gain_decibels - TRUE_PEAK_CEILING).abs() < 1e-9, "{matched:?}");
    }

    #[test]
    fn a_peak_over_the_ceiling_stops_only_a_gain_upward() {
        let hot = Levels { loudness: -30.0, true_peak: 0.5 };
        assert_eq!(hot.matched_to(-23.0), Match { gain_decibels: 0.0, loudness: -30.0, held_by_peak: true });
        assert_eq!(hot.matched_to(-35.0), Match { gain_decibels: -5.0, loudness: -35.0, held_by_peak: false });
    }

    #[test]
    fn compared_files_take_the_loudness_that_each_can_reach() {
        let limited = Levels { loudness: -9.0, true_peak: -0.1 };
        let dynamic = Levels { loudness: -30.0, true_peak: -4.0 };
        let common = common_loudness([limited, dynamic], TARGET_LOUDNESS);
        assert_eq!(common, -27.0);
        assert!([limited, dynamic].iter().all(|levels| (levels.matched_to(common).loudness - common).abs() < 1e-9));
        assert_eq!(common_loudness([limited], TARGET_LOUDNESS), TARGET_LOUDNESS);
        assert_eq!(common_loudness([], TARGET_LOUDNESS), TARGET_LOUDNESS);
    }

    #[test]
    fn silence_and_a_very_short_file_have_no_levels() {
        assert_eq!(measured(&vec![0.0; 96_000]), Err(SILENT));
        assert_eq!(measured(&sine(-6.0)[..9_600]), Err(TOO_SHORT));
        assert_eq!(measured(&[]), Err(TOO_SHORT));
    }

    #[test]
    fn a_sample_that_is_no_number_does_not_spoil_the_reading() {
        let mut samples = sine(-20.0);
        samples[7] = f64::NAN;
        samples[9] = f64::INFINITY;
        assert!((measured(&samples).unwrap().loudness + 20.0).abs() < 0.1);
    }
}
