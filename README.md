# M458S-Signal-Presence.WBSps.ca: the M458S Signal Presence Indicator

<!-- made:top -->
| Module | What it does | Live module | Archive document | Core code |
|---|---|---|---|---|
| **M458S Signal Presence Indicator** | DEAD AIR ALARM FOR ONE FLOW | [#presence](https://xtm.wbsps.ca/#presence) | new; from [M458](https://github.com/WardBeckSystems/MODULES.METER.M458-Quad-Peak-Overload-Indicator) | [wbs-signal-presence](https://github.com/WardBeckSystems/M458S-Signal-Presence.WBSps.ca/tree/main/rust/src) |
<!-- /made:top -->

The **M458S Signal Presence Indicator** finds dead air. A commentary line, a programme return or a transmitter
output that goes silent lights a lamp, raises the yellow dot alarm and sets a tally that another system can act on,
after a HOLD time that the operator sets. It clears after the signal is back for RETURN.

- The XTM shows eight of them under the footer's **ANALYZERS** drop-up ▸ **PRESENCE**.
- The Ward-Beck Audio Tap runs them (`/api/signal-presence`, crate `wbs-signal-presence`), whether a page looks or not.
- Model number: the M458 family (Quad Peak Overload Indicator), S for signal. From the DSP Modules Audit of
  2026-12-13 (2026|59), item 1.2, [XTM issue 117](https://github.com/WardBeckSystems/XTM.WBSps.ca/issues/117).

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

- `GET /api/signal-presence`: `{detectors: [{n, flow, channel, threshold_db, hold_s, return_s, label, state,
  dead_air, level_db, silent_s, flow_ok, flow_label, channels}], flows: [{id, label, channels}]}`
- `POST /api/signal-presence`: `{"n": 1 … 8, "flow"?, "channel"?, "threshold_db"?, "hold_s"?, "return_s"?, "label"?}`

## Parameters

<!-- made:params -->
| Path | Label | Kind | Range | Unit | Step |  |
|---|---|---|---|---|---|---|
| `signal-presence/<n>/dead_air`, n = 1 … 8 | M458S 1 · DEAD AIR | bool | true, false | – | – | get |
| `signal-presence/<n>/threshold`, n = 1 … 8 | M458S 1 · THRESHOLD | number | −80 … −20 | dBFS | 1 | get, set |
| `signal-presence/<n>/hold`, n = 1 … 8 | M458S 1 · HOLD | number | 1 … 120 | s | 1 | get, set |
| `signal-presence/<n>/return`, n = 1 … 8 | M458S 1 · RETURN | number | 0 … 60 | s | 0.5 | get, set |

All of them, with their values now: `GET /api/params`.
<!-- /made:params -->

## Hooks and handles

<!-- made:hooks -->
### DSP and engine

Crate [`wbs-signal-presence`](https://github.com/WardBeckSystems/M458S-Signal-Presence.WBSps.ca/tree/main/rust/src)

| Public item | What it does |
|---|---|
| `const THRESHOLD_DECIBELS: (f64, f64) = (-80.0, -20.0)` (`detector`) | THRESHOLD range in dBFS. |
| `const HOLD_SECONDS: (f64, f64) = (1.0, 120.0)` (`detector`) | HOLD range in seconds. |
| `const RETURN_SECONDS: (f64, f64) = (0.0, 60.0)` (`detector`) | RETURN range in seconds. |
| `const LABEL_LONGEST: usize = 8` (`detector`) | The user label: 8 characters (yellow dot matrix, house rule). |
| `struct Settings` (`detector`) | The settings of one detector. |
| `fn json(&self) -> Value` (`detector`, `Settings`) | The settings as JSON (JavaScript Object Notation). |
| `fn apply(&mut self, values: &Value) -> Result<(), String>` (`detector`, `Settings`) | Takes the keys of `values` that are there, each kept in its range. |
| `fn threshold(&self) -> f32` (`detector`, `Settings`) | The threshold as a linear peak. |
| `struct Detector` (`detector`) | The state of one detector. |
| `fn step(&mut self, settings: &Settings, peak: f32, seconds: f64) -> bool` (`detector`, `Detector`) | Takes one chunk: its peak (linear, over the channels watched) and its length in seconds. |
| `fn feed(&mut self, settings: &Settings, channels: &[Vec<f32>], rate: f64, chunk: usize, start_seconds: f64) -> Vec<(f64, bool)>` (`detector`, `Detector`) | Takes planar samples (`channels`, one slice a channel) in chunks of `chunk` frames at `rate` hertz, watching `settings.channel` (or all). |
| `fn word(&self, settings: &Settings) -> &'static str` (`detector`, `Detector`) | The state in one word. |
| `fn plug()` | Registers the plugin and the parameters with the host. |
| `const COUNT: usize = 8` | Detectors in the bucket. |
| `fn status() -> Value` | Gives GET /api/signal-presence. |
| `fn post(request: &serde_json::Map<String, Value>) -> Result<Value, String>` | Handles POST /api/signal-presence: one detector's settings. |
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

use wbs_signal_presence::detector::{Settings, Detector};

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
cargo test -p wbs-signal-presence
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

- **The alarm, with no code:** another system reads the IS-07 tally `signal-presence/<n>`, or the parameter
  `signal-presence/<n>/dead_air`.
- **The detector, in Rust:** `wbs_signal_presence::detector` has no thread and no flow. Make a `Settings`, give samples to
  `Detector::feed`, and it gives the times at which the alarm changed. With levels of your own, call `Detector::step`.
  [rust/examples/use_it.rs](rust/examples/use_it.rs) finds dead air in samples. The crate builds in the workspace of the Audio
  Tap.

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
| The lamp: green = signal, dark = silent under HOLD, red blinking = dead air | the face |
| Two lines of big blinking yellow DEAD AIR on the label screen | the face |
| The IS-07 tally `signal-presence/<n>` (true = dead air), label `M458S n · DEAD AIR · <label>` | the Tap's tally store, served by NMOS IS-07 |
| The parameter `signal-presence/<n>/dead_air` (read only), and THRESHOLD, HOLD, RETURN | LOGIC, IS-12, the API card |
| A line in the Tap log at each change | the Tap log |

## Files

| Path | What |
|---|---|
| `rust/src/detector.rs` | the settings and the state machine, with the golden tests |
| `rust/src/lib.rs` | the reader thread, the tallies, the API, the settings file |
| `rust/src/plugin.rs` | the Tap plugin: route, devices, parameters |
| `rust/examples/use_it.rs` | the smallest program that uses the detector |
| `web/index.ts`, `web/presence.ts`, `web/signal-presence.css` | the face |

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

## Licence

Apache 2.0 ([LICENSE](LICENSE), [NOTICE](NOTICE)).
