ready to land: OV1 (7 files, queued as the 4th entry, precheck OK): the land overlay builder now produces a closed overlay, refuses and names an open link, and refuses a staged write whose destination leaves the overlay.

## Answers
1. **Who creates the hub link, and why.** There is one builder. `landBuildOverlayV1` in `🚉️land/🪟️overlay/🟦️.ts` builds the overlays for the land flow, for `repo stage` and for the lanes' `boot.ts`. The `boot.ts` of L13 and every copy of it only call that function, so there is no second builder to fix. `🔣️.json` `overlay.links` listed `🌎️hub` (and `.🧬semio`, `✏️s`, `.cache`, `node_modules`) as "link unless staged". The reason was size: `🌎️hub/📦️packages/🦀️rust/🗑️generated` holds 424k build files. It was a size shortcut, not a deliberate shared mount. A link that nothing declares and nothing checks is the leftover.
2. **Is the land's own overlay affected?** Only in part.
   - The land flow clones any top folder that a stage names, so a staged hub path never wrote through the link.
   - Not staged, the hub is read from live, which is correct because nothing about it is staged.
   - The hole was every write that is not the top-level clone: lane copies after `boot.ts` (RS31, L11g, M1 and so on), `✏️s/node_modules`, and cloned symlinks. The land builder wrote staged entries with no check of the destination's realpath.
   - A staged rust or hub change cloned the whole hub with `cp -cR`, build output included.
   - So there is no train-correctness bug in the verdict itself, only the write-through hazard and the cost.
   - `repo stage` (`🎭️stage-run`) already replaced hub, `✏️s` and `.🧬semio` with real mirrors. The plain builder did not.

## Fix
- **New module `🪟️overlay/🔒️closure/🟦️.ts`:**
  - `landOverlayOpenLinksV1` and `landRequireClosedOverlayV1` walk the overlay without following links. A link must resolve inside the overlay or be a declared read-only mount.
  - A refusal names the link and its target (`land.overlay.open`, en and de).
  - `landRequireInsideOverlayV1` refuses a write or removal whose realpath leaves the overlay (`land.overlay.escape`, en and de).
- **Builder wiring (`landBuildOverlayV1`):**
  - Every staged write or delete is guarded before the `mkdir` or write.
  - The closure is asserted at the end of every build, before the warm marker is written.
  - `🌎️hub` is now a Rust root, like `✏️s`: a real folder with its members cloned or updated in place, `node_modules` bound as links, and `target`, `.git` and `🗑️generated` left out (new `overlay.skipped`).
  - The top-level whole-tree clone of a linked Rust root is gone. Clones and updates take a `skip` list.
- **Policy (schema-first, closed schema):**
  - `overlay.skipped`: `target`, `.git`, `🗑️generated`.
  - `overlay.mounts`: `.cache` and `.🧬semio`. Links into these, or at these, are allowed.
  - `overlay.toolchains`: `.venv`. Python venv interpreters sit outside every checkout.
  - `node_modules` stays a mount wherever it occurs. The real overlay held links in these classes: the hub, `.🧬semio`, `✏️s/**/dist` and `prototype` into `.cache`, and `.venv/bin/python*` into `~/.local/share/uv`.

## Proof (overlay boot-OV1, nice 15, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0`, direct bun; deleted at the end)
- **Independent oracle:** the Python `os.walk` plus `realpath` script `🧪️tests/🐍️closure-oracle.py`. A fixture test compares the TS walk with it on an overlay with internal links, mounts, a heavy member, a venv, an escaping link and a dangling one. Both give the same list.
- **Before:** the old builder's overlay had `🌎️hub` and `.🧬semio` as links to live at its root, plus 41 open links from the oracle (hub files writable, `.venv` links, `dist` links). The oracle run took 2.5 minutes on the ~100k-file overlay, under load 50 to 70.
- **After:** a cold rebuild with the staged builder via the real `landBuildOverlayV1` took 743 s under load. It finished with the closure assertion passing, and the oracle then gave `[]` on the full overlay (`work/open-after.json`).
  - The hub is a real folder.
  - `🗑️generated` is absent.
  - `landRequireInsideOverlayV1` allows `🌎️hub/Cargo.toml`.
  - It refuses `.🧬semio/…` and `🌎️hub/node_modules/…`.
- **Tests:**
  - closure 5/5, overlay-update 5/5, rust-root 4/4, inputs 4/4, snapshot copy 9/9, land main 74/74 and stage-run 11/11 (both with `--timeout 120000`). Under load, 8 land tests and 1 stage-run test time out at the default 5 s, and each passes alone.
  - Stage-restricted typecheck: passed, 27 files.
  - The typecheck caught an earlier signature clash with `📸️snapshot/🪟️copy`, which also calls `landCloneTreeV1(…, platform)`. I kept `platform` fourth and put `skip` fifth, so the existing tests stay untouched.
- **TDD:** the closure tests and the oracle were written together with the module. The builder tests were run only against the new builder, not red against the old one.

## Boot helper
`/Users/ueli/semio-wave-sp/1201/L13/boot.ts` and the RS31 and OV1 copies only call `landBuildOverlayV1`, so they inherit the fix once it lands. There is nothing to patch in the ticket scripts. Until it lands, the 00:40 addendum rules stand.

## Incident of this lane
While I edited, I wrote 5 land files into the LIVE tree for about 10 minutes (about 00:55 to 01:05). The stage-only rule says never to do that. I restored them byte-exact from `git show HEAD:` (HEAD equalled the pre-edit live content, checked by reverse-applying my edits and diffing). I removed the new closure folder from live. `git diff` of the five paths is empty, and the other lanes' diffs in the land folder are untouched. Anyone who saw land policy keys `skipped` or `mounts` between 00:55 and 01:05 saw this.

## Stage
`/Users/ueli/semio-wave-sp/1204/OV1/stage`, 7 files, no `after`. It was queued as the 4th line, after L11g. H452, which also touched the overlay module, has already landed, and its bases are the current live files.

## Risks
- `.🧬semio` and `.cache` stay writable links: they are the declared shared mounts. The write guard refuses any copy into them from the lanes.
- The first build after landing is cold, because the hub's `🗑️generated` and its link are replaced. Later builds are warm.
