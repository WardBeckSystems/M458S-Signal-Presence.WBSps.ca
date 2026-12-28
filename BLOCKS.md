# Block diagrams: Signal-Presence.WBSps.ca

Written from `blocks.json` by `tools/block_diagrams.py`; do not edit by hand. Solid lines: audio or data. Dotted lines: side chain or control.

## M458S Signal Presence Indicator

Read from: [rust/src/lib.rs](rust/src/lib.rs), [rust/src/plugin.rs](rust/src/plugin.rs), [rust/faults/src/probe.rs](rust/faults/src/probe.rs), [rust/faults/src/silence.rs](rust/faults/src/silence.rs), [rust/faults/src/settings.rs](rust/faults/src/settings.rs), [rust/faults/src/hold.rs](rust/faults/src/hold.rs), [rust/faults/src/loudness.rs](rust/faults/src/loudness.rs), [rust/faults/src/true_peak.rs](rust/faults/src/true_peak.rs)

```mermaid
flowchart LR
    M458S__input(["WATCHED FLOW"])
    M458S__channel{{"CHANNEL PICK"}}
    M458S__peak>"PEAK DETECTOR"]
    M458S__silence>"THRESHOLD"]
    M458S__dead_air[["DEAD AIR TIMER"]]
    M458S__dead_channel>"DEAD CHANNEL"]
    M458S__clip>"CLIP DETECTOR"]
    M458S__true_peak["TRUE PEAK 4X"]
    M458S__phase>"PHASE CORRELATION"]
    M458S__weighting["K-WEIGHTING"]
    M458S__loudness>"LOUDNESS LIMITS"]
    M458S__alarms(["IS-07 TALLIES"])
    M458S__input --> M458S__channel
    M458S__channel --> M458S__peak
    M458S__peak --> M458S__silence
    M458S__silence -.-> M458S__dead_air
    M458S__input --> M458S__dead_channel
    M458S__channel --> M458S__true_peak
    M458S__channel --> M458S__clip
    M458S__true_peak -.-> M458S__clip
    M458S__input --> M458S__phase
    M458S__channel --> M458S__weighting
    M458S__weighting --> M458S__loudness
    M458S__silence -.-> M458S__dead_channel
    M458S__dead_air -.-> M458S__alarms
    M458S__dead_channel -.-> M458S__alarms
    M458S__clip -.-> M458S__alarms
    M458S__phase -.-> M458S__alarms
    M458S__loudness -.-> M458S__alarms
```

| Block | Role | What it does | Parameters |
|---|---|---|---|
| WATCHED FLOW | input | One of 8 detectors; reads its MXL flow every 50 ms; a flow still for 250 ms is silence by wall clock | – |
| CHANNEL PICK | switch | ALL or one channel (silence, clip and loudness) | – |
| PEAK DETECTOR | detector | Sample peak per 10 ms chunk | – |
| THRESHOLD | detector | Silent when the peak is not over THRESHOLD (-80 to -20 dBFS) | `signal-presence/N/threshold` |
| DEAD AIR TIMER | control | Alarm after HOLD (1 to 120 s) silent; clears after RETURN (0 to 60 s) of signal | `signal-presence/N/hold` `signal-presence/N/return` `signal-presence/N/dead_air` |
| DEAD CHANNEL | detector | Optional: one channel silent while another has signal; same THRESHOLD, HOLD and RETURN | – |
| CLIP DETECTOR | detector | Run of full scale samples (default 3) or true peak over the ceiling (default -1); own HOLD and RETURN | – |
| TRUE PEAK 4X | filter | BS.1770-4 Annex 2 polyphase interpolator, 12 taps a phase | – |
| PHASE CORRELATION | detector | Each stereo pair over 400 ms; under the limit (default -0.8) for HOLD = inverted | – |
| K-WEIGHTING | filter | BS.1770 high shelf and high pass, then BS.1770 channel weights | – |
| LOUDNESS LIMITS | detector | Optional: short term (3 s) and integrated (gates -70 LUFS and -10 LU) outside their limits | – |
| IS-07 TALLIES | output | Lamps, tallies signal-presence/N and a log line on each change | – |
