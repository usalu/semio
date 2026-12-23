# Coordination state, 23 December 2026, 21:45

For whoever continues: read this, then `plan-2026-12-23.md` and `briefs/common.md`.

## Agents (resume with SendMessage to the id; their context is kept)

| Area | Id | State |
|---|---|---|
| core | a033d897536fe7239 | working |
| modeling | adc2c941901b7ab61 | working |
| viewport | a2818a73ac95afcc2 | working |
| paint | a8bc6d40d1b406568 | working |
| jobs | aeaf82e29388d3ba6 | working |
| multiuser | acfbe19dece648835 | working |
| objects | aeef270555109b7ed | working |
| uv | acd089ec57d464bea | working |
| colour | a34837db8510a9d5f | stopped by the usage limit at the start: design settled, kernels first |
| io | a7073f50e8919661d | working |
| mirrors | a136f9d464e472a27 | working |
| obj tests | ae617096b5f1f59b9 | waiting for the lane |
| reviews | a5d07491e20cb1e62 (commands), aca62a89defe0525a (engine, schema) | working |
| browser | session local_772152ed-d4e7-4784-8afa-04e712c08016 | waits for wasm-3, writes journeys and the page copy |

Done: review of the renderers (`requests/viewport.md`), expectations audit (`expectations-2026-12-23.md`).

## Rules agreed with the XLSX session

- Compile only under a memory grant, never outside the gate (kernel panic on 25 November). One lowpoly compiler next to one of theirs, turns alternate.
- An idle graph service that blocks memory: `repo --language=en service host status`, and only with 0 running and 0 waiting `repo --language=en service host stop`.
- `.cache/b/d`, `.cache/b/p`, `.cache/b/t`, `.cache/b/tmp/xlsx-*` are in use: do not clean. Do not touch store/👷️worker/📁️folder/✍️write and store/🔄️sync/🖥️native.

## Verified so far

- check-10 (20:10): the framework compiles; most lowpoly libraries compiled.
- wasm-2 (20:50): framework and all stdio formats compile for wasm32-wasip2; only lowpoly commands and modes failed (fixed since).
- paint mutation tests: 62 passed, 11 failed (number form in fixtures).
- Nothing has been seen in a browser.

## Next

1. `check-full` (errors to the owners), then `wasm-3`, then page on port 6078 and journeys.
2. When all areas are done: final check and tests against the live framework, not the frozen copy, then close the ticket.

# Lean mode, 22:10 (replaces the agent table above)

The user asked to save the weekly usage limit and to finish productive work early. All feature agents are stopped; do not resume them, their long contexts cost about 1 % of the weekly limit per minute together. One agent with a small context now brings the tree to a compiling state (`briefs/green.md`), then the browser session shows the page and runs the journeys. New features only after a page works, one at a time.
