# The MCP program is built once (31 December 2026)

Repair for `why-the-mcp-build-never-settles-2026-12-31.md`. Two stages, neither landed.

## Stage 1: `an-unchanged-mcp-program-is-not-built-again-stage`

- **What changes.** Before each build the launcher already computes a digest over the program's sources, compiler, producer and environment, and computes it again afterwards. Until now it threw that digest away. Now it keeps it, together with the digest of the bytes the compiler delivered.
- **Next start.** Same input digest, and the published program still has the recorded digest: nothing is built. In every other case it builds as before: inputs changed or unknown, program gone or replaced by another build, record damaged.
- **Where.** `📡️stdio/🎟️capacity/flight.ts` and the new `🧠️finished/`. `🌉️mcp/🟦️.ts` is not touched, so the light-front stages keep their base.
- **Record.** One small local file per manifest and mode under `.cache/f/mcp-finished`.
- **Also corrected.** `flight.json` expected 0 scheduled runs for unknown inputs. Live schedules them on purpose, and a later test in the same file requires it.

## Stage 2: `a-full-mac-keeps-its-last-mcp-program-stage` (after stage 1)

- **Below the hard mark of the disk policy** (15 GiB or 6 % on a Mac) nothing is built. The last finished program goes on serving. The session log says so once, with the program's age.
- **From hard mark plus hysteresis** the launcher looks at the inputs again and builds by itself. It looks every 60 s.
- **Contract.** The record also holds a digest over the protocol versions, tool schemas, tool modules and the two host policies. If it differs from the checkout, the preparation fails with a clear text in English and German.
- **Limit of that refusal (read in the gateway).** A failed preparation leaves a program that already answers in place, as after every failed build today. So the refusal is said, but the old program is not taken away. Taking it away needs a change in the gateway.
- **No finished program yet:** it builds as before, also on a full disk. Otherwise a new Mac would never get one.
- `repo dev mcp build os` never waits: whoever asks for a build gets it.

## State

| | Stage 1 | Stage 2 |
|---|---|---|
| Reach | clean | clean |
| Landing steps | 2 | 2 |
| Own tests, tried by hand in a protected copy | 10 of 10 | 18 of 18, with those of stage 1 |
| Official test run | queued | queued |
| Red counterpart (new tests, live's `flight.ts`) | queued | none of its own |
| Types | open | open |
| A real start on a Mac | **not done** | **not done** |

## Not known

- Whether the published bytes equal the bytes the compiler delivered on every Mac. If publishing changes them, stage 1 never skips. It would do no harm, but also no good. A real start twice in a row decides it.
- Whether the input digest is ready within its 30 seconds on a loaded Mac. If not, the inputs count as unknown and it builds.
- What the first build after landing costs on g1-m03: every Mac builds once more, because no record exists yet.

## Order

`mcp-dependencies-load-stage` (open, not mine) also holds `mcp-native-preparation.ts`, in other lines. Whoever lands second needs a new base.
