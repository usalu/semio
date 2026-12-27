# 🎯️ A focused incremental unit stays on this machine (agent `growth`)

Stage: `~/.local/share/semio/focus-local-stage`, after `common-batch-7-stage`. Not landed.

## Rule

- A unit with `-C incremental` whose crate is in `SEMIO_UNIT_CACHE_FOCUS` is not offered to the fleet, also not on the retry after a memory refusal, and lends no job token. A cache hit is taken as before; unfocused units are offloadable as before.
- Fleet-only build: the focus wins, with one line in English and German per focused unit.
- TypeScript broker (component passes): a fleet-only pass now carries the focus and admits those crates; without that the focused unit would have been refused.

## Tests

- `🧪️tests/🎯️focus-local`: 2 pass, with offload left on. The stub fleet is a real scheduler with no worker; it records each offer. Vectors: focused stays and neighbour is offered; focus wins over fleet-only and says so; four broker cases.
- Without the change the first test fails (`kept` is offered).
- A real accepting worker was tried (in-process and as its own process); the unit was never run on this loaded hub within 240 s. So an accepted and returned neighbour is not proven here.
- `repo stage typecheck` over check-7 plus this stage: 233 files, exit 0 (before the broker test was added; the two changed files were checked again after).

## Found, not changed

- The focus is compared with the crate name (underscores); a hyphenated package name in `SEMIO_UNIT_CACHE_FOCUS` never matches, here and in the existing incremental rule.
- The native `repo cargo` chain passes an empty focus and so overwrites `SEMIO_UNIT_CACHE_FOCUS`: with the installed binary an explicit focus does not reach the wrapper (read in `🛤️session`, `focus: &[]`).
- A focused unit too large for this machine can no longer go to a bigger one.
- `growth-loop-stage` also edits `🎟️admission/🟦️.ts`: merge needed (not tried).

## Second typecheck (the two files changed after the first)

Naming `🎟️admission/🟦️.ts` also checks its test importers. They report errors about the history rows of admission tests (`peakChargedBytes`, `pressured` missing), seen in the same files earlier on 26 December without this change. None is in a file of this stage.
