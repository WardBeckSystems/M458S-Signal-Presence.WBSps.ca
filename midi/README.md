# MIDI 2.0 profile: Signal-Presence.WBSps.ca

Draft, under the development manufacturer identifier 7D. Written by `midi2_profiles.py` of the site building tools; do not edit by hand.

## Profile messages (universal System Exclusive sub-ID 2)

| Sub-ID | Message |
|---|---|
| `20` | Profile Inquiry |
| `21` | Reply to Profile Inquiry |
| `22` | Set Profile On |
| `23` | Set Profile Off |
| `24` | Profile Enabled Report |
| `25` | Profile Disabled Report |

## signal-presence (bucket ANALYZERS, 21)

Profile `7D 00 00 15 01`. Resources: ResourceList, DeviceInfo, X-State, X-ParameterList, X-Blocks, X-Blocks.

Blocks and connections: [BLOCKS.md](../BLOCKS.md).

The order is that of every control protocol of the Tap: the inputs, then the named parameters, then bare numbered controls.

### Inputs (source connected, signal state, level)

| Parameter | Kind |
|---|---|
| `inputs/signal-presence/mNs-N-read-N/source` | text |
| `inputs/signal-presence/mNs-N-read-N/state` | enum |
| `inputs/signal-presence/mNs-N-read-N/level_db` | number |

### Parameters

| Parameter | Kind |
|---|---|
| `signal-presence/N/clip` | bool |
| `signal-presence/N/clip_ceiling` | number |
| `signal-presence/N/clip_hold` | number |
| `signal-presence/N/clip_on` | bool |
| `signal-presence/N/clip_return` | number |
| `signal-presence/N/clip_samples` | number |
| `signal-presence/N/dead_air` | bool |
| `signal-presence/N/dead_channel` | bool |
| `signal-presence/N/dead_channel_on` | bool |
| `signal-presence/N/hold` | number |
| `signal-presence/N/integrated_maximum` | number |
| `signal-presence/N/integrated_minimum` | number |
| `signal-presence/N/integrated_on` | bool |
| `signal-presence/N/loudness` | bool |
| `signal-presence/N/loudness_hold` | number |
| `signal-presence/N/loudness_return` | number |
| `signal-presence/N/phase` | bool |
| `signal-presence/N/phase_correlation` | number |
| `signal-presence/N/phase_hold` | number |
| `signal-presence/N/phase_on` | bool |
| `signal-presence/N/phase_return` | number |
| `signal-presence/N/return` | number |
| `signal-presence/N/short_term_maximum` | number |
| `signal-presence/N/short_term_minimum` | number |
| `signal-presence/N/short_term_on` | bool |
| `signal-presence/N/threshold` | number |

An input reads `null` when nothing is connected, `connected` when the Tap does not measure it, `silent` or `active` when it does. A level is given only while the state is `active`.
