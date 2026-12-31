# A booking names its own limit (30 December 2026)

Nothing was run and nothing type-checked (the hub is paused). Nothing was landed. Checked only: every JSON of the three stages parses, the Python files compile, every `bases` entry equals its source, `stage.json` lists exactly the files of `tree/`.

## Stages (in `~/.local/share/semio/`)

| Order | Stage | Files | `stage-reach.py` |
|---|---|---|---|
| 1 | `a-booking-names-its-limit-stage` | 15 | STOP: contract 1, native 2 |
| 2 | `relay-books-alone-2-stage` (HELD) | 7 | STOP: worktree 4 |
| 3 | `relay-books-and-archive-is-bounded-2-stage` (HELD) | 19 | STOP: worktree 11 |

The two older held relay stages are untouched and superseded by 2 and 3.

## What and where (stage 1)

Paths below `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity`.

- **Schema:** `limitMegabytes` (1 to 1,048,576, English and German) in `Request` and `Grant` (`🧬️schema`); in the guard's `Subject`, plus `capLimit` (`share` or `booking`) in `Alarm` and `Cancel` and three new texts in English and German (`🛡️warden/🧬️schema`).
- **Writers:** `🎫️gate/🟦️.ts` (both places that write a grant), `🌦️forecast/🟦️.ts` (the quiet request is rebuilt field by field and would have dropped it), option `limitMegabytes` of the root command reservation (`🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🟦️.ts`), types in `📏️decision/🟦️.ts`.
- **Guard:** `🛡️warden/🔁️loop/🟦️.ts` reads it; `🛡️warden/🟦️.ts` hands it to the subject at the grant's pid and takes it as one more minimum in `capOf`.
- **A named limit ends the process at any level** when it is the cap: also a build-critical kind (not only reported) and a kind without a cap (`granted`).
- **No field:** request, grant row, decisions, alarm and cancel record and their words are as today, also for a stop at the 60 % share. `capLimit` and the wording that names which limit it was appear only when a booking named one (so `share` only for a named limit above the share). The notice therefore still calls an unnamed share the cap of the kind.
- **Nested bookings:** a process with a grant of its own is held to the lowest limit named by a grant of its pid or of a process above it (the process table says who is inside whom).
- **No Rust source changed.** The native gate builds its requests from the command line, which has no such option, and carries rows as plain values. It only needs the new schema built in.

## Where a named limit does not end a process

The first, second and third rows are named in the description of `limitMegabytes` (`Request`, `Grant`, `Subject`), English and German.

| Case | Why |
|---|---|
| Nested call under the inherited grant | The gate returns without writing a grant (`🎫️gate/🟦️.ts:488-490` on live; the root command reuse, `🦑️repo/…/🌡️host-capacity/🟦️.ts:179`), so its own limit is lost; only the outer one holds. Named in the schema. |
| Child processes the guard classifies on their own | The limit is on the booked process's subject, measured as the guard measures it (itself and unclassified children). |
| Door roots, MCP and other services, commands the `Never` or `Services` patterns name | The guard may not signal them. |
| Guard in observe mode | Alarm only. |
| Grant whose charge decayed to 0 MB on a process the guard does not classify | It gets no subject at all. |
| `ceiling` (compile units), `grantOver` | Unchanged; they do not read the limit. |
| Kind without a cap, limit above 60 % | As asked, a limit above the share changes nothing; such a kind has no cap today. |

## Readers: strict or tolerant of the new field

The capacity schema closes `Grant`, `Request` and `Waiter` (`additionalProperties: false`), so **older programs are strict**.

| Reader | Older program on a row with `limitMegabytes` |
|---|---|
| TypeScript `🎫️gate/📖️status/🟦️.ts:150,158` | grant is not a `Grant`: counted as a foreign grant |
| TypeScript `🎫️gate/📖️status/🟦️.ts:243` | waiter is skipped, and removed once it is older than the stale time |
| TypeScript `🎫️gate/🟦️.ts:82-101,219-264`, `🌱️growth-worker/🟦️.ts:33,65`, `🔼️upgrade/🟦️.ts:31` | the row is ignored (no inheritance, growth, upgrade) |
| Rust `🎫️gate/📋️rows/🦀️.rs:29,41` | grant and waiter rows are invalid |
| Rust `🎫️gate/📂️roster/🦀️.rs:128` | the invalid waiter is silently not in the queue |
| Rust `🎫️gate/📖️status/🦀️.rs:79,162` | counted as a foreign grant |
| TypeScript guard `🛡️warden/🔁️loop/🟦️.ts:203` | tolerant for the megabytes; loses the service mark and the charge |
| Rust `🦀️cargo-grant/🦀️.rs:175` (cancel records) | tolerant |
| TypeScript guard `🛡️warden/🔁️loop/🟦️.ts:242,892` (cancel records) | **strict**: an older guard or build drops, or deletes, a record with `capLimit` |

**So stage 1 waits for the native release.** It changes a contract file and two schema files the native programs take in (`include_str!`). No part of it is free of them, so it is not split.

## Order

1. Stage 1 with the native release. No row carries the field yet.
2. Once the installed native programs and the long-running TypeScript programs of the hub run the new code: stage 2.
3. Stage 3.

## The relay stages

- The relay names 4,096 MB, the archive build 4,096 MB (`🔁️replica/🎟️booking/🔣️.json`). The self-watch (`overOwnLimitV1`, `limitedV1`, `weighedApartV1`, the `watch` policy) is gone; the guard ends the program and the service manager starts the relay again. The relay now ends over 4,096 MB, before over 3,840.
- A build of the archive started by hand under a grant of a caller books nothing and names no limit.
- The wiring in `⌨️command/🟦️.ts` has no test of its own.

## Tests to run after the pause

New, written to be red on live's text (the no-field record cases are green there by their nature; they are red on the first text of this stage, which wrote `capLimit` for the share):

- `🛡️warden/🧪️tests/🎟️booked-limit/🟦️.test.ts` (`🔣️.json`, `🐍️.py`)
- `🧪️tests/🧾️booking-limit/🟦️.test.ts` (`🔣️.json`, `🐍️.py`)

Neighbours that could break: `🛡️warden/🧪️tests/🟦️.ts`, `🛡️warden/🧪️tests/🪓️memory-safety/🟦️.test.ts`, `🛡️warden/🧪️tests/🖥️interactive-service/🟦️.ts`, `🧪️tests/🧾️grant-record/🟦️.ts`, `🧪️tests/🟦️.ts`; `repo stage typecheck` for each stage; a native build of the capacity gate for stage 1.

Stages 2 and 3: `🤝️shared-worktree/🔁️replica/🎟️booking/🧪️tests/🟦️.ts`; stage 3 also `🔁️replica/🥾️bootstrap/🌙️nightly/🧪️tests/🟦️.ts`, `🔁️replica/🥾️bootstrap/🧪️tests/📏️room.test.ts` and `🧾️sidecar.test.ts`.
