# 🪫️ Children that get more items than the caller has left (2026-12-24)

Read on `/private/tmp/l1`. Patch: `exhausted-item-grant.patch` (applies to l1; the six files are identical in live and l1-split). Not compiled, tests not run.

`plugin_effect_turn` itself (`🔌️plugin/🏛️ownership/⚠️failure/🦀️.rs`) is already corrected in l1.

## Fixed in the patch
| Place | While a document loads | What happened with no item left |
|---|---|---|
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🛬️lifted/🧬️context/🦀️.rs:22` | yes: every typed command dispatched stages its context here | admitted anyway and posted more than the turn had; copy, capacity, release and depth were raised to the demand too |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/📥️receiving/📦️completed/🦀️.rs:79` | yes: every answer to a request, document content included | the zero check read the forced grant, so the step took the wire bytes and allocated |
| `🧰️framework/🔨️modules/🎭️actor/🎟️retained-turn/💼️job/🏠️state/🦀️.rs:20` | possible: when a guest job closes | closed a slot and posted its receipt |
| `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🎟️context/🌉️call/🦀️.rs:141` and `:153` | only after a fault or cancel | closed a cause and posted its receipt |

The whole receiver `step` now yields when no item is left.

## Same pattern, left to their owners (not raster load)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️evaluation/🦀️.rs:57` (and the three lines below), `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖥️host/📥️preview/🦀️.rs:82`, `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🗿️artifacts/🌊️flow/🧵️retained/📑️copy/🦀️.rs:634`: flow host evaluation, preview and copy check `should_yield` but no item. Flow is being worked on.
- `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/🎬️action/📥️import-snapshot-work/🦀️.rs:192`, `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained/📥️import-snapshot-work/🦀️.rs:30`: puzzle import turns take at least one unit.

## How it was searched
Every non-test `maximum_items:1`, `.max(..)` and `+n` on an item grant in `🧰️framework`, `✏️s` and `🌎️hub` (657 lines). Places with a zero check or an admission test in front (which include items) were dropped, the rest read where the grant comes from a step context or from the plugin and store crates. Grants passed in by a caller were judged by the nearest guard; the close and release helpers among them rely on the effect that created them, which was not traced to every caller.

## Tests
- `plugin_effect_turn`: no item, no effect, nothing posted; the next turn runs it.
- Answer receiver: every turn of one request answer is starved in a run of its own (deterministic), advances and allocates nothing, and the run ends with the same answer in the same number of funded turns.
- Not written: a sweep over a whole document load through the reactor; it needs an app harness and a compile to build.

## What this does not show
No site above was tied to the message "original lifecycle child receipt differs from its whole producer receipt" by a run. That message comes only from `original_lifecycle_unposted`; the forced grant in `plugin_effect_turn` is the presumed cause, and these are the other places of the same kind.

## Sweep over a whole Demo load (`load-grant-sweep-test.patch`, not compiled, not run)
Goes into the raster mounted test crate. It loads the Demo's own archive into a live `PluginRuntime`; per turn it pumps the live cleanup (the path the browser fault names) with 0, 1, 2, … 24 retained items left per turn, takes the fuel away at a step boundary chosen by the turn number, then polls funded. Each run must finish with the same counts and the same rendered composite.

Proof that it hits the fault: run it in a copy of l1 (it must pass), then apply `load-grant-sweep-old-behaviour.patch`, which restores the forced item in `plugin_effect_turn` (it must fail). r5 and p6 also still have the old line. **Until both runs have happened, the test proves nothing**: whether the Demo load reaches `plugin_effect_turn` with no item left is not established by reading.

Not reproduced: the guest's poll export itself, so the trace's exact sequence (a plain poll after a more-work answer with two send-message effects) is not asserted. The sweep sits one layer below it.
