# Test: M458S Signal Presence Indicator

## Automated test

From a clone of this repository alone: `node test/run.mjs` (it fetches the shell that
[module-interface.json](module-interface.json) names and writes `test/results/`; the guide is "Test a module" in the XTM's
[docs/SDK.md](https://github.com/WardBeckSystems/XTM.WBSps.ca/blob/main/docs/SDK.md#test-a-module)).

Run this command in the XTM ([XTM.WBSps.ca](https://github.com/WardBeckSystems/XTM.WBSps.ca)):

```sh
node tools/module-test.mjs Signal-Presence.WBSps.ca
```

The command uses [test/module-test.json](test/module-test.json). It checks these items:

| Check | What it checks |
|---|---|
| Links | The links in the documents |
| `cargo test -p wbs-fault-detectors -p wbs-signal-presence` | Silence: the Generators' tone 5 s, silence 15 s, tone 5 s sets DEAD AIR at 15 s and clears it at 22 s. Each other condition on test signals: a dead channel; full-scale samples and an inter-sample over; an inverted pair (not an unrelated or one-sided one); loudness at −23 LUFS as EBU Tech 3341 cases 1 and 3, and outside its limits; a stopped writer. With no page: the reader thread sets and clears the tallies of a flow that writes in real time. |
| The XTM, headless, on ANALYZERS ▸ PRESENCE | 8 M458S modules, their 32 lamps and their 40 setting rings |
| `GET /api/signal-presence` (only when the Tap answers) | The keys `detectors`, `flows` |

## Test by hand

1. Open TONES ▸ REF TONES and start a POD-33 REF tone. Open ANALYZERS ▸ PRESENCE. On M458S 1 pick that flow as SOURCE
   and set HOLD to 5 S. Make sure that the lamp is green and the SOURCE screen is green.
2. Stop the tone. Make sure that the lamp goes dark, then after 5 s blinks red, and the label screen shows two lines
   of big blinking yellow DEAD AIR.
3. Open DISCOVERY ▸ NMOS IS-07. Make sure that the tally `M458S 1 · DEAD AIR` is true. Open LOGIC: make sure that
   `signal-presence/1/dead_air` is true.
4. Start the tone again. Make sure that after RETURN (2 s) the lamp is green, the label is back and the tally is false.
5. Click the label screen, type a name (8 characters) and press ENTER. Make sure that it shows in yellow and that the
   tally's label has it.

6. Click the CLIP lamp: THRESHOLD shows the ceiling. Send a tone at +0 dBFS. Make sure that CLIP blinks red and the
   tally `signal-presence/1/clip` is true. Do the same for PHASE (a stereo flow with one side inverted) and LOUD
   (pick R128, send a tone at −14 dBFS).

Last test by hand: not recorded.

## Test this repository alone

A clone of this repository is enough: the shared crates come from git.

```sh
cargo test --locked --manifest-path rust/Cargo.toml
cargo test --locked --manifest-path rust/faults/Cargo.toml
```
