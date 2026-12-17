# Signal-Presence.WBSps.ca: the M458S Signal Presence Indicator

The **M458S Signal Presence Indicator** finds dead air. A commentary line, a programme return or a transmitter
output that goes silent lights a lamp, raises the yellow dot alarm and sets a tally that another system can act on,
after a HOLD time that the operator sets. It clears after the signal is back for RETURN.

- The XTM shows eight of them under the footer's **ANALYZERS** drop-up ▸ **PRESENCE**.
- The Ward-Beck Audio Tap runs them (`/api/signal-presence`, crate `wbs-signal-presence`), whether a page looks or not.
- Model number: the M458 family (Quad Peak Overload Indicator), S for signal. From the DSP Modules Audit of
  2026-12-13 (2026|59), item 1.2, [XTM issue 117](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/117).

## What each detector gives

| Output | Where |
|---|---|
| The lamp: green = signal, dark = silent under HOLD, red blinking = dead air | the face |
| Two lines of big blinking yellow DEAD AIR on the label screen | the face |
| The IS-07 tally `signal-presence/<n>` (true = dead air), label `M458S n · DEAD AIR · <label>` | the Tap's tally store, served by NMOS IS-07 |
| The parameter `signal-presence/<n>/dead_air` (read only), and THRESHOLD, HOLD, RETURN | LOGIC, IS-12, the API card |
| A line in the Tap log at each change | the Tap log |

## How to use

The steps are in [module.json](module.json). Set HOLD longer than the normal pauses of the programme: speech has gaps of a
few seconds. Set THRESHOLD above the noise of the line. Each detector watches one flow and changes nothing in it. The
alarm runs in the Tap, also when no page is open. Click the label to give the line its name; the alarm, the tally and the
log then say that name.

## Controls

| Control | Range | What it does |
|---|---|---|
| Label (yellow, click to name) | 8 characters | the user's name of the line |
| SOURCE | OFF or any MXL flow | the flow it watches |
| CHANNEL | ALL or 1 … n | the channels that count |
| THRESHOLD | −80 … −20 dBFS | a sample peak under it is silence |
| HOLD | 1 … 120 s | silence before DEAD AIR |
| RETURN | 0 … 60 s | signal before the alarm clears |
| Lamp | | green: signal; dark: off, or silent under HOLD; red blinking: dead air |

Time is counted in samples of the flow, in 10 ms chunks, so the alarm comes at HOLD to 10 ms. A flow that stops
writing, or that goes away, counts as silence by the wall clock. The settings are kept in `signal-presence.json`
beside the Tap log.

## API

- `GET /api/signal-presence`: `{detectors: [{n, flow, channel, threshold_db, hold_s, return_s, label, state,
  dead_air, level_db, silent_s, flow_ok, flow_label, channels}], flows: [{id, label, channels}]}`
- `POST /api/signal-presence`: `{"n": 1 … 8, "flow"?, "channel"?, "threshold_db"?, "hold_s"?, "return_s"?, "label"?}`

## Reuse it

- **The alarm, with no code:** another system reads the IS-07 tally `signal-presence/<n>`, or the parameter
  `signal-presence/<n>/dead_air`.
- **The detector, in Rust:** `wbs_signal_presence::detector` has no thread and no flow. Make a `Config`, give samples to
  `Detector::feed`, and it gives the times at which the alarm changed. With levels of your own, call `Detector::step`.
  [rust/examples/use_it.rs](rust/examples/use_it.rs) finds dead air in samples. The crate builds in the workspace of the Audio
  Tap.

## Files

| Path | What |
|---|---|
| `rust/src/detector.rs` | the settings and the state machine, with the golden tests |
| `rust/src/lib.rs` | the reader thread, the tallies, the API, the settings file |
| `rust/src/plugin.rs` | the Tap plugin: route, devices, parameters |
| `rust/examples/use_it.rs` | the smallest program that uses the detector |
| `web/index.ts`, `web/presence.ts`, `web/signal-presence.css` | the face |

## Test

[TEST.md](TEST.md)

## Licence

Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)).
