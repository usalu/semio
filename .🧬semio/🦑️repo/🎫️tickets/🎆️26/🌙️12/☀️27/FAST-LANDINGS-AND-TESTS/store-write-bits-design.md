# 🔒️ Write bits for the package store

## What is sealed today
`sealJavascriptDependencyGenerationV1` (`📦️dependencies/💾️storage/🔒️seal`) runs right after the ready
descriptor is written (`💾️storage/🟦️.ts:701`). It clears the write bits of the generation, its
`node_modules` and each `@scope` folder. So bindings cannot be repointed, but **package folders and all files
stay writable**, and that is what an overlay reaches through its links. Windows: no-op.

## Proposal
Seal at the same moment, in the same function: every folder and every regular file of the generation
(`w/<n>/node_modules` included) loses its write bits. Symbolic links are left alone (`chmod` follows them).

## Who writes after the seal

| writer | what happens | needed |
|---|---|---|
| retirement (`discard*`, `♻️collection`) | removes the tree | unseal first. `discard*` calls `unseal`, which must then walk the whole tree. The collection walk restores `0700` on folders itself; unlinking a read-only file is fine on POSIX. |
| collection, ready marker (`♻️collection:261`) | `unlinkSync` inside the sealed folder fails and the error is swallowed: **already so today** | unseal the generation folder before unlinking |
| repair and re-publication | build a new generation | nothing, if no path patches in place (to verify) |
| install scripts | the managed install runs with `ignore-scripts` | nothing |
| patches | applied by the installer before the seal | nothing |
| adoption from a donor (`🪞️adopt`) | a clone keeps the donor's modes | the adopted tree is unsealed before it is changed, then sealed |
| dedupe and links | darwin clones, the pinned install copies; no hard links into the cache is assumed (`💾️storage:321` speaks of one) | **verify**: with a hard link `chmod` would seal the cache file too |
| binding and relinking (`♻️collection:325`, `🔗️consumers`) | links in the checkout or in a lane, not in the generation | nothing |
| tools at run time (`node_modules/.cache`, `.vite`, caches inside a package folder) | the root already refuses; inside a package it works today and would fail | **the unknown**: run the parked catch (`store-catch-stage`) once over a full day and list what writes |
| busy-file retirement (`retireBusyFileV1`) | moves files of the installer cache, outside the generation | nothing |

## Windows
Only the read-only attribute on files exists: it stops writing and truncating, not creating, renaming over
(mostly refused) or deleting folder entries. `rm` of read-only files needs the attribute cleared first
(Node does, Rust and `cmd` do not). Keep folders as they are; the ready receipt and the Python link oracle
stay the check.

## Cost
One `chmod` per entry at publication: about 60 000 per generation, seconds, once. Unsealing costs the same at
retirement, inside the paged, cancellable walk. Existing generations are sealed when next published, not
rewritten.

## Tests that would notice
- `💾️storage/🔒️seal/🧪️tests` (`🟦️.ts`, `🐍️links.py`): the law to extend to files and package folders.
- `♻️collection/🧪️tests` (`🟦️.ts`, `dead-roots`, `relink`) and `💾️storage/🧪️tests/🧹️tree-removal`,
  `🎯️scoped-retirement`: retirement over sealed trees.
- `🪞️adopt/🧪️tests` (with `♻️resume`): changing a clone of a sealed donor.
- `💾️storage/🧪️tests/🔓️patched-cache`, `⏭️resume-published`, `🌱️seeded`, `🔗️member-providers`, `🧾️content-recheck`;
  `🧾️generation/🧪️tests`, `🔗️consumers/🧪️tests`, `🪴️image-growth/🧪️tests/removal-only.test.ts`.
- Any test that writes into a fixture generation after publishing it.

Not built, not run: taken from reading the sources; rows marked verify are open.

## Found on the way: the ready marker of a retiring generation (for its owner)

`R/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/♻️collection/🟦️.ts:261` unlinks `policy.readyMarker` before
renaming the generation to its tombstone (`:262`), so that a half-removed tree never counts as ready.
On macOS and Linux the generation folder is sealed (no write bit), the unlink fails with `EACCES`, and `catch{}` hides it.
Left on disk: nothing if the removal completes; if it is cancelled or runs out of budget, a half-removed tombstone
that still carries the ready marker (and, if the rename fails, a marked generation that was meant to be unready).
Fix: unseal the generation folder before the unlink, and report an unlink that fails for another reason than absence.
