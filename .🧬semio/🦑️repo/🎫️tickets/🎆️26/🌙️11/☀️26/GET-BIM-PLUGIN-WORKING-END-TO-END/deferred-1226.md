# ⏳️ Waiting until the component is linked (26 December 2026)

The warden cancelled a patch build at 00:23 (memory). To run later in one go through `repo capacity run --memory=<MB> --`:

1. Variants of rows 13, 15, 27 and 1 on top of the package patches (nine rejected hunks; watch for a double `options` field on the test `Rig` and for keys bound twice). Then size, lock and syntax checks of everything applied, and `sequence-all-1226.md`.
2. Delete the throwaway trees `~/.frz/ccy-w*`, `ccy-all`, `ccy-v0`, `ccy-v1`, `ccy-v2`.

Done and unaffected: the package patches in the order pin-mirror, T, E1, A, B, C (`-after-others`), D (`-after-others`), E34 apply on `ccy` without rejects; 360 crates within limits, locks clean, 129 changed Rust files parse (checked 00:04).

Note: the four `rows-{13,15,27,1}-after-packages-ccy-1225.patch` files exist, written by the stopped subagent. Treat them as unverified (one may be the cancelled build): check or rebuild them in step 1. `~/.frz/ccy-w` is its working tree.
3. Build `pkg-E2-ccy-1226.patch` (per-element digests): the originals of edited files are in `~/.frz/e2-base`, edited ones in `~/.frz/ccy-pE34`, new files listed in `pkg-E2-ccy-1226.md`; it goes after E34.

Also done 26.12.: pin-mirror and the source part of T applied to `~/.frz/ccx` (not compiled).
4. Build `pkg-help-ccy-1226.patch` (row 19 help): originals in `~/.frz/help-base`, edited and new files in `~/.frz/help-new`; then dry-run it on top of the package sequence (it touches the manifest type, so expect every `AppDefinition` literal). All its tests are NOT RUN.

## State at the rest (26.12., coordinator: no new features)

Nothing is only in memory: patches and reports are in the ticket, sources in `~/.frz`. No agent and no process of this session is running.

Order after the link: items 1 to 4 above through the gate, then `ccy` compiles without patches, then one patch after another.

Order of the patches:

1. `pkg-pin-mirror-ccy-1225`, 2. `pkg-T-ccy-1225` (both already in `ccx`: pin-mirror whole, T without its test).
3. `pkg-E1`, `pkg-A`, `pkg-B`, `pkg-C-after-others`, `pkg-D-after-others`, `pkg-E34`, then E2 and help once built. The plain `pkg-C` and `pkg-D` are for applying without the others.
4. The rows patches in the order of `rows-ccy-1225.md`; on top of the packages, rows 13, 15, 27 and 1 need the `-after-packages` variants (unverified).

Do not delete before the items are done: `ccy-v2` and `ccy-w` (variants), `ccy-pE34` and `e2-base` (E2), `help-base` and `help-new` (help), the `ccy-p*`, `ccy-r*` and `ccy-rows*-base` trees (to remake a patch that no longer applies).

Watch out: compile fixes that reach `ccy` change the base under every patch; dry-run each again before applying. `make-rows-patch-1225.py` diffs against the clone named in `PATCH_BASE`, never against the current `ccy`, so compile fixes are not undone by a rebuilt patch.
