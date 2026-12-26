// Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
//! Each condition of the XTM (Ward-Beck XTM console) issue XTM#286, proven on test signals.

use wbs_fault_detectors::{Alarms, Probe, Settings};
use wbs_generators::Tone;

const RATE: f64 = 48_000.0;

/// `seconds` of the Generators' tone at `level_decibels` dBFS (decibels relative to full scale).
fn tone(frequency: f64, level_decibels: f64, seconds: f64) -> Vec<f32> {
    let mut generator = Tone::new(frequency, level_decibels, RATE);
    let mut samples = vec![0f64; (seconds * RATE).round() as usize];
    generator.fill(&mut samples);
    samples.into_iter().map(|sample| sample as f32).collect()
}
fn silence(seconds: f64) -> Vec<f32> {
    vec![0.0; (seconds * RATE).round() as usize]
}
fn inverted(samples: &[f32]) -> Vec<f32> {
    samples.iter().map(|sample| -sample).collect()
}
/// Feeds in 50 millisecond reads, as the reader thread does.
fn feed(probe: &mut Probe, settings: &Settings, channels: &[Vec<f32>]) {
    for start in (0..channels[0].len()).step_by(2400) {
        let part: Vec<Vec<f32>> = channels.iter().map(|channel| channel[start..(start + 2400).min(channel.len())].to_vec()).collect();
        probe.feed(settings, &part, RATE);
    }
}
fn settings() -> Settings {
    Settings { flow: "test".into(), ..Settings::default() }
}

#[test]
fn a_clean_stereo_programme_raises_nothing() {
    let mut probe = Probe::default();
    let settings = Settings { dead_channel_on: true, short_term_on: true, integrated_on: true, short_term_minimum: -30.0, ..settings() };
    let programme = tone(1000.0, -23.0, 20.0);
    feed(&mut probe, &settings, &[programme.clone(), programme]);
    assert_eq!(probe.alarms(), Alarms::default());
}

#[test]
fn silence_raises_dead_air_after_hold_and_clears_after_return() {
    let settings = Settings { hold_seconds: 2.0, return_seconds: 1.0, ..settings() };
    let mut probe = Probe::default();
    feed(&mut probe, &settings, &[silence(1.9)]);
    assert!(!probe.alarms().dead_air);
    feed(&mut probe, &settings, &[silence(0.2)]);
    assert!(probe.alarms().dead_air);
    feed(&mut probe, &settings, &[tone(1000.0, -23.0, 0.9)]);
    assert!(probe.alarms().dead_air);
    feed(&mut probe, &settings, &[tone(1000.0, -23.0, 0.2)]);
    assert!(!probe.alarms().dead_air);
}

#[test]
fn a_dead_channel_in_a_multichannel_flow_is_named() {
    let settings = Settings { dead_channel_on: true, hold_seconds: 2.0, ..settings() };
    let mut probe = Probe::default();
    let live = tone(1000.0, -23.0, 3.0);
    feed(&mut probe, &settings, &[live.clone(), live.clone(), silence(3.0), live]);
    assert_eq!(probe.alarms().dead_channels, vec![2]);
    assert!(!probe.alarms().dead_air);
    // a pause of the whole flow neither clears it nor raises the others
    feed(&mut probe, &settings, &[silence(1.0), silence(1.0), silence(1.0), silence(1.0)]);
    assert_eq!(probe.alarms().dead_channels, vec![2]);
    assert!(probe.apply(&Settings { dead_channel_on: false, ..settings }));
    assert!(probe.alarms().dead_channels.is_empty());
}

#[test]
fn consecutive_full_scale_samples_are_clipping_on_their_channel() {
    // the ceiling at 0 decibels true peak: a tone under full scale cannot pass it
    let settings = Settings { clip_ceiling_decibels: 0.0, clip_return_seconds: 1.0, ..settings() };
    let hot: Vec<f32> = tone(100.0, 3.0, 0.5).into_iter().map(|sample| sample.clamp(-1.0, 1.0)).collect();
    let mut probe = Probe::default();
    feed(&mut probe, &settings, &[tone(100.0, -6.0, 0.5), hot]);
    assert_eq!(probe.alarms().clipped_channels, vec![1]);
    feed(&mut probe, &settings, &[tone(100.0, -6.0, 1.1), tone(100.0, -6.0, 1.1)]);
    assert!(probe.alarms().clipped_channels.is_empty(), "cleared after RETURN");
}

#[test]
fn a_true_peak_over_the_ceiling_is_clipping_with_no_full_scale_sample() {
    // a quarter-rate sine at 45 degrees: samples at −3 dBFS, true peak 0 decibels true peak
    let over: Vec<f32> = (0..24_000).map(|frame| (std::f64::consts::FRAC_PI_2 * frame as f64 + std::f64::consts::FRAC_PI_4).sin() as f32).collect();
    assert!(over.iter().all(|sample| sample.abs() < 0.71));
    let mut probe = Probe::default();
    feed(&mut probe, &settings(), std::slice::from_ref(&over));
    assert_eq!(probe.alarms().clipped_channels, vec![0]);
    let mut off = Probe::default();
    feed(&mut off, &Settings { clip_on: false, ..settings() }, &[over]);
    assert!(off.alarms().clipped_channels.is_empty());
}

#[test]
fn clipping_waits_for_its_hold() {
    let settings = Settings { clip_hold_seconds: 1.0, ..settings() };
    let hot: Vec<f32> = tone(100.0, 3.0, 0.9).into_iter().map(|sample| sample.clamp(-1.0, 1.0)).collect();
    let mut probe = Probe::default();
    feed(&mut probe, &settings, std::slice::from_ref(&hot));
    assert!(probe.alarms().clipped_channels.is_empty());
    feed(&mut probe, &settings, &[hot]);
    assert_eq!(probe.alarms().clipped_channels, vec![0]);
}

#[test]
fn an_inverted_pair_is_named_and_an_unrelated_or_one_sided_pair_is_not() {
    let settings = Settings { phase_hold_seconds: 1.0, phase_return_seconds: 1.0, ..settings() };
    let programme = tone(1000.0, -23.0, 2.0);
    let mut probe = Probe::default();
    feed(&mut probe, &settings, &[programme.clone(), programme.clone(), programme.clone(), inverted(&programme)]);
    assert_eq!(probe.alarms().inverted_pairs, vec![2]);
    assert!((probe.correlation().unwrap() + 1.0).abs() < 1e-3);
    feed(&mut probe, &settings, &[programme.clone(), programme.clone(), programme.clone(), programme.clone()]);
    assert!(probe.alarms().inverted_pairs.is_empty(), "cleared after RETURN");
    let mut other = Probe::default();
    feed(&mut other, &settings, &[programme.clone(), tone(1700.0, -23.0, 2.0), programme.clone(), silence(2.0)]);
    assert!(other.alarms().inverted_pairs.is_empty());
    // 5.1: the centre against the LFE (Low-Frequency Effects) is no pair
    let mut surround = Probe::default();
    let quiet = silence(2.0);
    feed(&mut surround, &settings, &[programme.clone(), programme.clone(), programme.clone(), inverted(&programme), quiet.clone(), quiet]);
    assert!(surround.alarms().inverted_pairs.is_empty());
}

/// EBU (European Broadcasting Union) Tech 3341 test cases 1 and 3: stereo 1 kilohertz at −23 dBFS reads −23 LUFS
/// (Loudness Units relative to Full Scale); −36, −23 and −36 dBFS read −23 integrated, by the relative gate.
#[test]
fn loudness_reads_as_ebu_tech_3341() {
    let settings = Settings { short_term_on: true, integrated_on: true, ..settings() };
    let mut probe = Probe::default();
    let programme = tone(1000.0, -23.0, 20.0);
    feed(&mut probe, &settings, &[programme.clone(), programme]);
    assert!((probe.short_term_loudness().unwrap() + 23.0).abs() < 0.1);
    assert!((probe.integrated_loudness().unwrap() + 23.0).abs() < 0.1);
    let mut gated = Probe::default();
    let mut parts = tone(1000.0, -36.0, 10.0);
    parts.extend(tone(1000.0, -23.0, 60.0));
    parts.extend(tone(1000.0, -36.0, 10.0));
    feed(&mut gated, &settings, &[parts.clone(), parts]);
    assert!((gated.integrated_loudness().unwrap() + 23.0).abs() < 0.1, "{:?}", gated.integrated_loudness());
}

#[test]
fn loudness_outside_its_limits_alarms_short_term_and_integrated() {
    let settings = Settings { short_term_on: true, integrated_on: true, loudness_hold_seconds: 1.0, loudness_return_seconds: 1.0, ..settings() };
    for (level, loud) in [(-14.0, true), (-40.0, true), (-23.0, false)] {
        let mut probe = Probe::default();
        let programme = tone(1000.0, level, 8.0);
        feed(&mut probe, &settings, &[programme.clone(), programme]);
        assert_eq!(probe.alarms().short_term, loud, "short-term at {level}");
        assert_eq!(probe.alarms().integrated, loud, "integrated at {level}");
    }
    // short-term returns with the level; a new programme clears integrated
    let mut probe = Probe::default();
    let hot = tone(1000.0, -14.0, 8.0);
    feed(&mut probe, &settings, &[hot.clone(), hot]);
    let good = tone(1000.0, -23.0, 6.0);
    feed(&mut probe, &settings, &[good.clone(), good]);
    assert!(!probe.alarms().short_term && probe.alarms().integrated);
    assert!(probe.reset_integrated());
    assert!(!probe.alarms().integrated);
    // silence is not a loudness fault
    let mut quiet = Probe::default();
    feed(&mut quiet, &settings, &[silence(8.0), silence(8.0)]);
    assert!(!quiet.alarms().short_term && !quiet.alarms().integrated);
}

#[test]
fn a_stopped_writer_is_silent_and_clears_clipping() {
    let settings = Settings { hold_seconds: 1.0, clip_return_seconds: 1.0, ..settings() };
    let mut probe = Probe::default();
    let hot: Vec<f32> = tone(100.0, 3.0, 0.5).into_iter().map(|sample| sample.clamp(-1.0, 1.0)).collect();
    feed(&mut probe, &settings, &[hot]);
    assert!(probe.idle(&settings, 1.1));
    assert!(probe.alarms().dead_air && probe.alarms().clipped_channels.is_empty());
}
