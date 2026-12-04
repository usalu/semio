ready to land: /Users/ueli/semio-wave-sp/1203/S1/stage (3 edited sources + 1 edited remap module + 1 fixed test, 2 new test folders with fixture, Python oracle and real-rustc tests; no gate run here (train checks); depends on U1c, U3c)

# S1: portable compiler-unit entries and checkout frame (worker theme 9)

## Measured first
1. Real wrapper, real Cargo (nightly-2026-07-20, trim-paths, lane root set), the same 4-crate workspace (lib, proc-macro, build.rs + OUT_DIR include, bin) built at two paths into one cache (`co-a/ws`, `co-b/deeper/ws`, scripts in `/Users/ueli/semio-wave-sp/1203/S1/measure/`): all first-level keys equal (mbase, mmacros, build_script_build, mmid), but a crate with `include_str!(concat!(env!("CARGO_MANIFEST_DIR"),..))` missed in the second path with the SAME key: the stored entry held the raw `CARGO_MANIFEST_DIR` env-dep value, the raw absolute dependency path (`.../co-a/ws/base/data.txt`), and a `.d` template with the first checkout's paths, and `lookupUnitV1` compared them against the second checkout raw (class A).
2. The machine's real lookup log (`.cache/b/r/m/u/y/lookups*.jsonl`, 4,939 rows, 1,749 slots, 12/02 22:19 to 12/03 15:13): 2,319 same-slot pairs between consecutive lanes with different keys, by differing key component (class B, C, D):
   - 1,260 (54 %) differ in `args.remap` + `args.source` + `⟨recorded-name⟩` only (1,171 of them also cascade through extern digests): lane p3d9d81 compiled 995 of its units in Cargo's package frame (`--remap-path-prefix=<pkg>=<name>-<version>`, source `src/lib.rs`), every other lane in the one workspace frame (`=.`, source `a/b/src/lib.rs`). Cause: the workspace frame root came only from `SEMIO_UNIT_CACHE_WORKSPACE_ROOT` or from the location of the (sealed copy of the) wrapper script; a checkout the launcher did not name (a seal, task view, scratch overlay, second clone) got no frame.
   - 1,018 (44 %) differ in no own component, only in extern digests: the cascade of an upstream unit that was framed differently.
   - 37 (1.6 %) differ in `source` (real edits: correct invalidation), 2 in an env value.
3. Existing `snapshot-roots` real-rustc test failed at baseline on this machine because its temp dir sits behind the `/var` -> `/private/var` link (rustc names the real path, the remap names the link): fixed with `realpathSync`, it passes with the stage (and shows seal 1 -> seal 2 `miss, local-hit, miss`).

## Fix (at the source, wired into the real call sites)
- `🧭️remap/🟦️.ts` `frameRootV1(declared, cwd, manifest)`: declared root when it holds the package, else the nearest ancestor with `.cargo/config.toml` + `Cargo.toml`; never for registry / git checkouts. Called in `wrapRustcV1` for the `workspace` that feeds `workspaceFrameV1` (class B/C/D).
- `💾️store/🟦️.ts` entries are now root-neutral at rest: `publishUnitV1` / `lookupUnitV1` / `restoreUnitV1` take `roots` (`portableRootsV1`), store dependency paths, env-dep values, dependency file and messages with root tokens (`rootsNeutralV1`), and localise at lookup / restore (`rootsLocalV1`, `localEntryV1` for the interface settle). Retention rows still computed from the raw paths. `📜️script.ts` passes `roots` at all four call sites. `🛰️fleet/📥️adopt` stores the fleet's portable text as is (the uploader already sent portable text), so local, spool and fleet entries are one form (class A).
- No compat layer; old raw entries simply never match tokens and age out; `OUTPUT_DETERMINISM` untouched (keys unchanged).

## Proof (bun, nice 10, one process, mirror of the touched trees + stage)
- `💾️store/🧪️tests/🗺️roots/` 6/6: 7 vectors (`🔣️.json`, en/de description), independent Python oracle (`🐍️.py`) equal to TS and fixture; both directions (neutral names no directory, another checkout restores); store round trip across two paths (entry JSON holds neither path; restored `.d` and messages name the new checkout; one changed byte of the included file and a changed env value are misses); real rustc: `miss, local-hit, miss`.
- `🧭️remap/🧪️tests/🗺️frame-root/` 3/3: 10 layout vectors + Python oracle + real rustc with a declared and an undeclared checkout at different places: `miss, local-hit, miss` and one remap text; RED with only the `frameRootV1` call removed (`miss, miss, miss`).
- Existing: store contract 26/26, key 11/11, portable 43/43, fleet pipeline 7/7 and stale 1/1, snapshot-roots 5/5 (with the realpath fix), remap 15/16 (the failing one, "every kind built in two checkouts", times out at the 5 s default under load 90 and also fails on live: pre-existing).
- Stage-restricted `tsc` over the 7 touched files: no error in them (111 errors elsewhere are the mirror lacking `.d.mts`, same on live).

## Open (honest)
- Build-script run entries (`lookupBuildRunV1`, env `facts`) still compare lane-neutral text only; no measured miss class from them in this pass.
- Class D (extern cascade) should shrink with class B; re-measure `lookups.jsonl` after landing (pairs differing only in extern digests, and pairs differing in `args.remap`, should drop toward the 1.6 % real edits).
- Not run: a full Cargo build of the repo through the new wrapper, Windows, `repo land check`.
