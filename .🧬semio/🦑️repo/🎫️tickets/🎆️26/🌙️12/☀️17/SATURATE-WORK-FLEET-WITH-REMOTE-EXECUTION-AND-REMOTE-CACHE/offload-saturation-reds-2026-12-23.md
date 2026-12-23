# Red test files of the fleet baseline, 23.12 (13:35-15:20)

Each red was asked a second time on another worker. No file was run on the hub, so "real defect" is not proven for any of them.

## Red on two workers (candidates for a real defect)

| file | workers | failing test | last change to the module (file time before the first red) | last commit |
|---|---|---|---|---|
| `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🌱️incremental/🟦️.ts` | g1-m21, g1-m15 | no failing test named in the kept lines | 23.12 02:21 `🧬️schema/🔣️.json` | fc3819f4fcd 23.12 04:03 🐙️ueli🎆️26🌙️06☀️04🚩️783 |

## Red once, unconfirmed (asked first in the next round)

| file | worker | failing test |
|---|---|---|
| `🏃️process/⏳️stage-wait/🧪️tests/stage-wait.test.ts` | g1-m15 | a stage wait finishes, stalls bilingually or is cancelled, equal to Python |
| `🏃️process/🎛️owned-execution/📥️capture/🧪️tests/⏱️deadline/🟦️.ts` | g1-m08 | no failing test named in the kept lines |
| `🏃️process/🏗️build/🌡️host-capacity/🎫️gate/🧗️ladder/🧪️tests/🟦️.test.ts` | g1-m11 | native ladder vectors derive a closed current projection independently in SQLite |
| `🏃️process/🏗️build/🌡️host-capacity/🛡️warden/📸️pressure-checkpoint/🧪️tests/v2-current.test.ts` | g1-m16 | no failing test named in the kept lines |
| `🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🏞️broker-spare/🟦️.ts` | g1-m11 | no failing test named in the kept lines |
| `🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🛡️warden-hold/🟦️.ts` | g1-m07 | uncovered warning publishes a localized cancellable wait without a grant |
| `🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🟦️.ts` | g1-m07 | The host capacity schema agrees with Ajv, an independent validator, on every definition and every probe |
| `🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧗️ladder/🟦️.ts` | g1-m11 | no failing test named in the kept lines |
| `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/💾️store/🧪️tests/🗺️roots/🟦️.ts` | g1-m07 | an entry published in one checkout is served in another and a changed byte is a miss |
| `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🧪️tests/🚫️denied/🟦️.ts` | g1-m08 | no failing test named in the kept lines |
| `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🧪️tests/🟦️.ts` | g1-m08 | no failing test named in the kept lines |
| `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🆔️metadata/🟦️.ts` | g1-m13 | no failing test named in the kept lines |
| `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🏖️scratch/🧪️tests/🟦️.ts` | g1-m02 | no failing test named in the kept lines |
| `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/📸️snapshot-roots/🟦️.ts` | g1-m07 | no failing test named in the kept lines |
| `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🔄️recheck/🟦️.ts` | g1-m15 | no failing test named in the kept lines |
| `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🕵️leaks/🟦️.ts` | g1-m02 | no failing test named in the kept lines |
| `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🟦️.ts` | g1-m07 | no failing test named in the kept lines |
| `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🧠️preflight/🟦️.ts` | g1-m21 | no failing test named in the kept lines |
| `📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🪢️wedge/🟦️.ts` | g1-m21 | no failing test named in the kept lines |
| `📚️library/🏗️build/🌐️remote-cache/💾️store/🧪️tests/🤝️handover/🟦️.ts` | g1-m07 | no failing test named in the kept lines |
| `📚️library/🏗️build/🌐️remote-cache/🖥️server/🧪️tests/🧵️signature-hammer/🟦️.ts` | g1-m08 | 300 signed requests in flight: every answer is right, and the pool takes the verification off the event loop |
| `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🌅️first-ready/🟦️.ts` | g1-m21 | no failing test named in the kept lines |
| `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧪️tests/🧷️failure-log/🟦️.ts` | g1-m08 | no failing test named in the kept lines |

## Machine causes

- The bazel reds of this morning (pinned tool not provisioned) no longer appear: they are recorded as not verified since missing-tool.
- Timing: no file passed on its second worker so far, so none is shown to be load or timing.

The list of unconfirmed files is also kept as `🗑️generated/offload-run/unconfirmed.jsonl`.
