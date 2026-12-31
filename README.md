# M458S-Signal-Presence.WBSps.ca: the M458S Signal Presence Indicator

<!-- made:blocks -->
## Block diagrams

Solid lines: audio or data. Dotted lines: side chain or control. What each block does: [BLOCKS.md](BLOCKS.md).

### M458S Signal Presence Indicator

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

<!-- /made:blocks -->

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M458S Signal Presence Indicator** | DEAD AIR, CLIPPING, PHASE AND LOUDNESS ALARMS FOR ONE FLOW | [#presence](https://xtm.wbsps.ca/#presence) | new; from [M458](https://github.com/WardBeckSystems/MODULES.METER.M458-Quad-Peak-Overload-Indicator) | [wbs-signal-presence](https://github.com/WardBeckSystems/M458S-Signal-Presence.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

The **M458S Signal Presence Indicator** probes one flow for faults. It alarms on silence (dead air), a dead channel,
clipping, phase inversion and loudness outside its limits. A fault lights one of four lamps, raises the yellow dot
alarm and sets a tally that another system can act on, after a HOLD time. It clears after RETURN without the fault.

- The XTM shows eight of them under the footer's **ANALYZERS** drop-up ▸ **PRESENCE**.
- The Ward-Beck Audio Tap runs them (`/api/signal-presence`, crate `wbs-signal-presence`), whether a page looks or not.
- Model number: the M458 family (Quad Peak Overload Indicator), S for signal. From the DSP Modules Audit of
  2026-12-13 (2026|59), item 1.2, [XTM issue 117](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/117).

## Manual

<!-- made:manual -->
The same manual is in the console: put the pointer on the module and press **?**.

### M458S Signal Presence Indicator

#### What it is for

The M458S watches one line and gives an alarm when the line is silent, clips, is out of phase or has the wrong loudness. Use it for a commentary line or a transmitter output that nobody listens to all the time.

#### How it works

The Audio Tap runs the detectors, also when no page is open. Each module watches one flow and does not change its sound. A fault must last for the time of HOLD before the lamp blinks. The alarm clears when the line is good for the time of RETURN. The four lamps have their own settings: click a lamp, and the three lower screens show the settings of that lamp.

#### On the face

| No. | Control | What it does |
|---|---|---|
| 1 | **Label** | Shows your name for the line, up to 8 characters. Click it to type the name. In an alarm it shows the fault in large blinking words. |
| 2 | **SILENT** | Green: there is signal. Dark: the line is silent, but not yet for the time of HOLD. Blinking red: alarm. Click it for its settings. |
| 3 | **CLIP** | Blinking red: the true peak goes over the limit, or samples stand at full scale. |
| 4 | **PHASE** | Blinking red: one channel of a stereo pair is flipped. |
| 5 | **LOUD** | Blinking red: the loudness is outside its limits. This lamp starts off. |
| 6 | **SOURCE** | Selects the flow to watch. OFF watches nothing. |
| 7 | **CHANNEL** | Selects ALL, one channel, or EACH. With EACH, one dead channel also gives an alarm. |
| 8 | **THRESHOLD** | Sets the limit of the lamp that you clicked. SILENT goes from −80 to −20 dBFS and starts at −50. CLIP goes up to 0 dBTP. PHASE takes a correlation. LOUD takes R128, A85 or a short limit. |
| 9 | **HOLD** | Sets how long a fault lasts before the alarm. SILENT has 1 to 120 s and starts at 10 s. |
| 10 | **RETURN** | Sets how long the line must be good before the alarm clears, from 0 to 60 s. SILENT starts at 2 s. |

#### How to watch a commentary line for silence

1. Click SOURCE and pick the flow of the line.
2. Set CHANNEL to ALL.
3. Click SILENT.
4. Set THRESHOLD above the noise of the line.
5. Set HOLD longer than the normal pauses in the speech.
6. Click the Label and type the name of the line.

**Result:** SILENT is green while people speak, and it blinks red when the line stays silent.

#### How to find one dead channel of a stereo line

1. Click SOURCE and pick the flow.
2. Set CHANNEL to EACH.

**Result:** The alarm shows DEAD CHANNEL when one channel is silent and the other has signal.

#### How to watch the loudness of an output

1. Click SOURCE and pick the output flow.
2. Click LOUD.
3. Set THRESHOLD to R128 or A85.
4. Set HOLD to the time that a fault may last.

**Result:** LOUD is green while the loudness is inside its limits.

#### If something is wrong

| What you see or hear | Why | What to do |
|---|---|---|
| The alarm comes in normal pauses. | HOLD is shorter than the pauses. | Click SILENT and set a longer HOLD. |
| SILENT stays green, but no person speaks. | The noise of the line is above THRESHOLD. | Click SILENT and set a higher THRESHOLD. |
| HOLD does not change the alarm that you want. | The lower screens belong to a different lamp. | Click the lamp of that alarm first, then set HOLD. |
| The Label shows NO TAP. | The Audio Tap does not run on this computer. | Start the Ward-Beck Audio Tap. |

#### Good to know

- The Tap also gives each alarm to the network as an IS-07 tally (an event of NMOS, Networked Media Open Specifications).
<!-- /made:manual -->

## Front

<!-- made:front -->
<img src="docs/front.png" alt="The front of the M458S Signal Presence Indicator" height="560">
<!-- /made:front -->

## In its bucket

<!-- made:bucket -->
<img src="docs/bucket.png" alt="The whole bucket: PRESENCE in the XTM" width="100%">
<!-- /made:bucket -->

## Its board

<!-- made:board -->
Hold the model number M458S for 0.6 s: the board opens.

<img src="docs/pcb.png" alt="The board: IN, GUIDE, CIRCUIT, SETTINGS, OUT" width="100%">
<!-- /made:board -->

## How to use

<!-- made:use -->
Open the XTM at [#presence](https://xtm.wbsps.ca/#presence). The [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap) must run on the same computer.

1. PICK the flow to watch at SOURCE.
2. PICK ALL or one channel at CHANNEL.
3. SET THRESHOLD. A level under it is silence.
4. SET HOLD, the silence before the alarm.
5. SET RETURN, the signal that clears it.
6. WATCH the lamp. Green means signal.
7. WATCH it blink red: silence longer than HOLD.
<!-- /made:use -->

The steps are in [module.json](module.json). Set HOLD longer than the normal pauses of the programme: speech has gaps of a
few seconds. Set THRESHOLD above the noise of the line. Each detector watches one flow and changes nothing in it. The
alarms run in the Tap, also when no page is open. Click the label to give the line its name; the alarm, the tally and the
log then say that name. Click a lamp: THRESHOLD, HOLD and RETURN then set that condition.

## Controls

| Control | Range | What it does |
|---|---|---|
| Label (yellow, click to name) | 8 characters | the user's name of the line |
| Lamps SILENT, CLIP, PHASE, LOUD | | green: watched and well; dark: off, or silent under HOLD; red blinking: alarm. Click: its settings |
| SOURCE | OFF or any MXL flow | the flow it watches |
| CHANNEL | ALL, EACH or 1 … n | the channels that count; EACH is ALL with the dead channel alarm |
| THRESHOLD (SILENT) | −80 … −20 dBFS | a sample peak under it is silence |
| THRESHOLD (CLIP) | OFF, −3 … 0 dBTP (API −9 … 0) | a true peak over it is clipping |
| THRESHOLD (PHASE) | OFF, −0.95 … −0.2 (API −1 … 0) | a stereo pair correlated under it is inverted |
| THRESHOLD (LOUD) | OFF, R 128, A/85, short-term −18 | the loudness limits; the API sets any limits |
| HOLD | 0 … 120 s | the fault lasts this long before the alarm (silence: at least 1 s) |
| RETURN | 0 … 60 s | this long without the fault before the alarm clears |

## The conditions

| Condition | Fault | Default |
|---|---|---|
| Dead air | every watched channel under THRESHOLD | on; HOLD 10 s, RETURN 2 s |
| Dead channel | one channel under the silence THRESHOLD while another has signal; with the silence HOLD and RETURN | off |
| Clipping | true peak (ITU-R BS.1770 Annex 2) over the ceiling, or `clip_samples` consecutive full-scale samples | on; −1 dBTP, 3 samples, HOLD 0 s, RETURN 2 s |
| Phase | correlation of a stereo pair over 400 ms under the limit (5.1: L R and Ls Rs) | on; −0.8, HOLD 2 s, RETURN 2 s |
| Loudness | short-term (3 s) or integrated (gated) loudness outside its limits, with the windows and gates of EBU Tech 3341 | off; limits start at R 128 (−24 … −22 LUFS integrated), HOLD 3 s, RETURN 3 s |

Clipping, phase and dead channel are kept for each channel or pair. Integrated loudness is judged after 3 s of
programme and counts until a new source, a preset pick, or `{"n": 1, "reset": true}`. Silence is not a loudness fault.

Time is counted in samples of the flow, in 10 ms chunks. A flow that stops writing, or that goes away, counts as
silence by the wall clock. The settings are kept in `signal-presence.json` beside the Tap log. After an update of the
Tap, a detector with a source also watches clipping and phase.

## Ins and outs

<!-- made:io -->
| Module |  | Flow | Channels | Rate |
|---|---|---|---|---|
| M458S | in | the MXL flow that you pick | – | – |

Control by a protocol: each line of [Parameters](#parameters) has the same path in NMOS IS-12, NMOS IS-07 (a tally), Ember+ and SMPTE ST 2138. By RPC, `signal-presence/1/threshold` is `GetSignalPresence1Threshold` and `SetSignalPresence1Threshold`; by OSC, the address `/signal-presence/1/threshold`.
<!-- /made:io -->

## API

<!-- made:api -->
The Tap answers on `http://localhost:8467`. The answers below are from a Tap with no settings, cut where "…" stands. Send a body with `curl -s localhost:8467/<route> -d '<body>'`.

**`GET /api/signal-presence`**

```json
{
  "detectors": [
    {
      "flow": "",
      "channel": null,
      "threshold_db": -50,
      "hold_s": 10,
      "return_s": 2,
      "…": "9 more keys"
    },
    "… 7 more"
  ],
  "flows": [
    { "id": "wbs-flow-master-stereo", "label": "Ward-Beck Master Bus (Float32 5.1)", "channels": 6 },
    "… 338 more"
  ]
}
```

**`POST /api/signal-presence`**. The answer is the new state, as `GET` gives it.

```jsonc
{"n":1,"flow":"wbs-flow-ref-tone"}
{"n":1,"threshold_db":-50}
```
<!-- /made:api -->

- `GET /api/signal-presence`: `{detectors: [{n, flow, channel, label, every setting below, state, dead_air,
  dead_channel, clip, phase, loudness, short_term_fault, integrated_fault, dead_channels, clip_channels,
  inverted_pairs, level_db, silent_s, true_peak_decibels, correlation, short_term_lufs, integrated_lufs, flow_ok,
  flow_label, channels}], flows: [{id, label, channels}]}`
- `POST /api/signal-presence`: `{"n": 1 … 8, any of "flow", "channel", "label", a setting of Parameters, "reset"}`.
  The keys of silence are `threshold_db`, `hold_s`, `return_s`; the others are named as their parameters, with
  `clip_ceiling_decibels` and `_seconds` on the times (`clip_hold_seconds`, `phase_return_seconds`, …).

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `signal-presence/<n>/dead_air`, n = 1 … 8 | M458S 1 · DEAD AIR | bool | true, false | – | – | get |
| `signal-presence/<n>/threshold`, n = 1 … 8 | M458S 1 · THRESHOLD | number | −80 … −20 | dBFS | 1 | get, set |
| `signal-presence/<n>/hold`, n = 1 … 8 | M458S 1 · HOLD | number | 1 … 120 | s | 1 | get, set |
| `signal-presence/<n>/return`, n = 1 … 8 | M458S 1 · RETURN | number | 0 … 60 | s | 0.5 | get, set |
| `signal-presence/<n>/dead_channel`, `clip`, `phase`, `loudness` | the alarms | bool | true, false | – | – | get |
| `signal-presence/<n>/dead_channel_on`, `clip_on`, `phase_on`, `short_term_on`, `integrated_on` | the conditions | bool | true, false | – | – | get, set |
| `signal-presence/<n>/clip_ceiling` | CLIP CEILING | number | −9 … 0 | dBTP | 0.1 | get, set |
| `signal-presence/<n>/clip_samples` | CLIP SAMPLES | number | 1 … 100 | samples | 1 | get, set |
| `signal-presence/<n>/phase_correlation` | PHASE CORRELATION | number | −1 … 0 | – | 0.05 | get, set |
| `signal-presence/<n>/short_term_minimum`, `short_term_maximum`, `integrated_minimum`, `integrated_maximum` | loudness limits | number | −60 … 0 | LUFS | 0.5 | get, set |
| `signal-presence/<n>/clip_hold`, `clip_return`, `phase_hold`, `phase_return`, `loudness_hold`, `loudness_return` | times | number | 0 … 120 (clip hold 10, returns 60) | s | 0.5 | get, set |

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-fault-detectors`](https://github.com/WardBeckSystems/M458S-Signal-Presence.WBSps.ca/tree/main/rust/faults):
the detectors, with no thread, flow or host.

| Public item | What it does |
|---|---|
| `struct Settings` | The settings of one detector: each condition's threshold, HOLD and RETURN. |
| `struct Probe` | All the conditions of one flow: `feed` planar samples, `idle` when the writer stops, `alarms`. |
| `struct Alarms` | What is in alarm: dead air, dead channels, clipped channels, inverted pairs, loudness. |
| `struct Detector` | The silence state machine alone. |
| `struct Hold` | HOLD and RETURN of one condition. |
| `mod loudness`, `mod true_peak` | BS.1770 short-term and integrated loudness, and true peak. |
| `mod matched` | MATCH: the integrated loudness and the true peak of stereo audio, the gain that brings it to -23 LUFS and stops at -1 dBTP, and the common loudness of files that are compared (the carts and the A/V PLAYER). |

Crate [`wbs-signal-presence`](https://github.com/WardBeckSystems/M458S-Signal-Presence.WBSps.ca/tree/main/rust/src):
the Tap plugin.

| Public item | What it does |
|---|---|
| `fn plug()` | Registers the plugin and the parameters with the host. |
| `const COUNT: usize = 8` | Detectors in the bucket. |
| `fn status() -> Value` | Gives GET /api/signal-presence. |
| `fn post(request: &serde_json::Map<String, Value>) -> Result<Value, String>` | Handles POST /api/signal-presence. |
| `fn start()` | Starts the reader thread. |
| `fn devices() -> Vec<wbs_plugin::Device>` | The eight detectors as devices. |

### Face

| Export | File | What it is |
|---|---|---|
| `class PresenceView` | [web/index.ts](web/index.ts) | The view of the PRESENCE bucket. |
| `const fresh` | [web/presence.ts](web/presence.ts) | The state with no Tap. |
| `const presence` | [web/presence.ts](web/presence.ts) | The one client of the face. |

`data-*` handles (the code looks for them): `data-sp`, `data-sp-label`, `data-sp-lamp`, `data-sp-v`, `data-state`, `data-step`, `data-step-dir`.
<!-- /made:hooks -->

## Build with it

<!-- made:build -->
The crate `wbs-signal-presence` is a member of the workspace of the [Ward-Beck Audio Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap), where this repo is `modules/Signal-Presence.WBSps.ca`. It builds there, not alone. Another crate of the workspace uses it with:

```toml
[dependencies]
wbs-signal-presence = { path = "../../Signal-Presence.WBSps.ca/rust" }
```

The example [rust/examples/use_it.rs](rust/examples/use_it.rs):

```rust
//! Finds dead air in samples of your own with the detector of the M458S: 1 second of signal, then 3 seconds of silence.

use wbs_signal_presence::detectors::{Settings, Detector};

fn main() {
    let settings = Settings { threshold_decibels: -50.0, hold_seconds: 2.0, ..Settings::default() };
    let mut samples = vec![0.5_f32; 48_000];
    samples.resize(4 * 48_000, 0.0);
    // chunks of 480 frames (10 milliseconds at 48 kilohertz), the first sample at 0 seconds
    let changes = Detector::default().feed(&settings, &[samples], 48_000.0, 480, 0.0);
    println!("dead air from {:.2} s", changes[0].0);
    assert!(changes.len() == 1 && changes[0].1 && (changes[0].0 - 3.0).abs() < 0.02);
}
```

Build and test:

```sh
git clone --recurse-submodules https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap && cd Ward-Beck-Audio-Tap
cargo test -p wbs-fault-detectors -p wbs-signal-presence
cargo run -p wbs-signal-presence --example use_it

# the face, in the XTM
git clone --recurse-submodules https://github.com/WardBeckSystems/XTM.WBSps.ca && cd XTM.WBSps.ca
npm install && npx vite
```
<!-- /made:build -->

## Reuse it

<!-- made:reuse -->
- **As a Tap plugin**: `wbs-signal-presence` plugs into the Audio Tap. Put it in the dependencies of `host/`; the host finds its `plug()`. Leave it out, and the Tap runs without it.
- **As a face**: the XTM mounts this repo as `Signal-Presence.WBSps.ca/`. The face imports the parts that it shares (the module shell, the dot screens) from the `src/` of the XTM, so it runs inside the XTM or a page with that folder. The XTM uses it so (`src/app.ts`):

  ```ts
  mountLazy(presenceStageElement, () => import('../Signal-Presence.WBSps.ca/web'), (loaded, element) => new loaded.PresenceView(element).build());
  ```
- **Licence**: Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)). Keep the notices. Ward-Beck Systems is a trademark; the licence does not cover the name.
<!-- /made:reuse -->

- **The alarm, with no code:** another system reads the IS-07 tallies `signal-presence/<n>` (dead air),
  `signal-presence/<n>/dead_channel`, `/clip`, `/phase` and `/loudness`. A channel or pair that has alarmed has its own
  tally too: `/clip/<channel>`, `/dead_channel/<channel>`, `/phase/<first channel>`.
- **The detectors, in Rust:** `wbs-fault-detectors` has no thread and no flow. Make a `Settings` and a
  `Probe`, give planar samples to `Probe::feed`, and read `Probe::alarms`.

## Test

<!-- made:test -->
The tests and the procedure by hand: [TEST.md](TEST.md). From the XTM's folder:

```sh
node tools/module-test.mjs Signal-Presence.WBSps.ca
```
<!-- /made:test -->

## What each detector gives

| Output | Where |
|---|---|
| Four lamps: green = well, dark = off or silent under HOLD, red blinking = alarm | the face |
| Two lines of big blinking yellow (DEAD AIR, DEAD CHANNEL, CLIPPING, PHASE INVERTED, LOUDNESS) on the label screen | the face |
| The IS-07 tally `signal-presence/<n>` (true = dead air), label `M458S n · DEAD AIR · <label>` | the Tap's tally store, served by NMOS IS-07 |
| The parameter `signal-presence/<n>/dead_air` (read only), and THRESHOLD, HOLD, RETURN | LOGIC, IS-12, the API card |
| A line in the Tap log at each change | the Tap log |

## Files

| Path | What |
|---|---|
| `rust/faults/` | the crate `wbs-fault-detectors`: settings, detectors, and the tests of each condition |
| `rust/tests/tallies_with_no_page.rs` | the alarms become tallies with no page open |
| `rust/src/lib.rs` | the reader thread, the tallies, the API, the settings file |
| `rust/src/plugin.rs` | the Tap plugin: route, devices, parameters |
| `rust/examples/use_it.rs` | the smallest program that uses the detector |
| `web/index.ts`, `web/presence.ts`, `web/conditions.ts`, `web/signal-presence.css` | the face |

## MIDI (Musical Instrument Digital Interface) 2.0

See [midi/README.md](midi/README.md) and `midi/profile.json`. The profile is a draft and a generator writes it. It lists `dead_air`, `threshold`, `hold` and `return` for each detector.

## Install and deploy

The plugin is part of the Audio Tap (`modules/Signal-Presence.WBSps.ca`). The installers of the Tap include it.
To build it from the source:

1. Get [Ward-Beck-Audio-Tap](https://github.com/WardBeckSystems/Ward-Beck-Audio-Tap).
2. In the Tap, run `git submodule update --init Generators PTP Watermark modules`.
3. Run `cargo build --release`.
4. On Linux, run `linux/install.sh` to install your build as a user service.

The face ships with the XTM. The owner of the site deploys it with `python3 deploy.py` in the XTM.

## Test this repository alone

A clone of this repository is enough: the shared crates come from git.

```sh
cargo test --locked --manifest-path rust/Cargo.toml
cargo test --locked --manifest-path rust/faults/Cargo.toml
```

## Licence

Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)).
