# 🧪️ TypeScript suites on live plus merges (2026-12-24 13:16–13:26)

Tree: `/private/tmp/h1`, brought to live plus the landing plan (496 prepared files); nothing written to live. One suite process at a time, under `repo capacity run`; no Rust.

## Passed
- bun 1.4.2, 20 files, 278 tests: raster editor config, import drop and refusals, merge-layers, image panel, sqlite snapshot, mask; shard-client recycle (4 files) and terminal-first-turn; png and image decode; command-decode; document-rebind (2 files); actor-trap, actor-timers; pending-layers.
- vitest, one worker, 68 of 69 tests in 7 suites: guest-recovery state, shell-restart (16/16), keyboard-areas, raster-keyboard-journey, keyboard-lines, ui-composition.

## Failed
| Suite | Cause |
| --- | --- |
| `Paint2dHost/📏️view-aids` (does not load) | the generated tokens `ui/🎨️styling/🤖️generated/🔤️tokens` (live, 12-22) lack `STYLING_MARK_PALETTES`; live's generator has to run |
| `guest-recovery/notice-retry`, 1 of 5 ("withdraws the notice while the failed instance has no successor") | fails the same with the port's production files put back to live: not the port. Expects an empty string, the notice renders its frame. Not run on unmerged live |

## Fixed in the patch
`guest-recovery-port-on-live.patch`, shell-restart "opens no old document when the person asked for a new one": the test spied on the frozen `pluginActorTraps` of l2. Its runtime mock now hands out a copy.

## Not run
- TypeScript type check: out of memory with the whole shell project at 2.5 GB heap, and with only the 20 changed files below the shell at 2 GB; 4 GB was never admitted. It needs a quiet machine.
- `📥️command-ingress-pages/🟦️.ts` has no test of its own. The website switches (batch 3) have no tests among the landing files.
- To run the named vitest suites the repo's include list has to be overridden (`geometry-suites.config.ts` in the copy): the default level includes one unrelated test.
