# Unit cache: `semio-framework-value-control-reply` rlib mixes two upstream crate hashes (2026-12-15)

## Failure

k15 failed linking `semio-os-kernel-dsl-derive` (descriptor-emitter prerequisite, host):

```
Undefined symbols: __RNvMs5_Cs37qsjAbOvnA_..._physicalNtB5_10ValueError7literalCsjIIDUTpK38v_..._reply
  referenced from __RNvCsjIIDUTpK38v_..._reply8occupied in libsemio_framework_value_control_reply-61ed0ab4053a9cb3.rlib(...cgu.1.rcgu.o)
```

## Findings (measured, not guessed)

- The `physical` crate exists as two host variants in the lane: `c5a2...` (canonical `-7076...`, crate hash `Cs37qsjAbOvnA`) and `e86c...` (canonical `-9016...`, crate hash `CseMpw965qjaR`). `reply` therefore exists twice (`c78c...` against 7076, `42f2...` against 9016) and both get the same canonical `-C metadata` / `-C extra-filename` (`61ed0ab4053a9cb3`), because slot metadata deliberately leaves extern bytes out. Both have the same `stable_crate_id`; their rmetas are correct (each records the SVH of its own physical).
- The objects inside both rlibs are byte-identical (`cgu.0`, `cgu.1` same sha) and each rlib is internally inconsistent: `cgu.0` defines `ValueError::literal` under `CseMpw965qjaR`, `cgu.1` references it under `Cs37qsjAbOvnA`. `nm` on the rlib shows two different disambiguators for one upstream crate. One rustc run cannot produce that.
- The event log shows the two reply compiles ran concurrently (pids 68441/68442, 23:57, both about 107 s, ended 20 ms apart, same slot `d18f2fbf...`).
- Root cause: the scheduler gives every compile the lane-wide `-Z temps-dir=<lane>/z`. rustc names its codegen files `<crate>-<extra-filename>.<crate>.<hash>-cgu.<n>.rcgu.o` (verified with `-C save-temps`: two compiles with equal crate name and suffix write the same file names into one temps dir). Cargo never meets this because its extra-filename is per unit; the unit cache makes it equal for all units of one slot (canonical metadata), so two concurrent compiles of the same crate against different upstream variants overwrite and archive each other's `.rcgu.o`. The cache then published the corrupt rlibs under their (correct) keys.
- Not the key: the keys differ (extern digests differ), not share-generics, not a profile mismatch, not incremental (no `-C incremental` for these units).

## Fix

- `🧵️lane/🟦️.ts`: new `compilerTemporaryUnitDirectoryV1` (first `layout.compilerTemporaryUnitCharacters` = 8 hex of SHA-256 of the unit's resolved cargo output directory, unique per cargo unit); `compilerTemporaryArgumentsV1` takes the output directory and hands rustc `-Z temps-dir=<lane>/z/<unit>`.
- `📜️script.ts`: passes `resolve(cwd,unit.outDir)`.
- Schema first: unit-cache `🧬️schema/🔣️.json` `layout.compilerTemporaryUnitCharacters: 8`; path-envelope `🧬️schema/🔣️.json` `temporaryUnitCharacters: 8`; `📏️path-envelope/🟦️.ts` models the extra path segment (worst temporary path on macOS root is 219 of 256).
- Oracles updated for the envelope: `📏️path-envelope/🧪️tests/🐍️.py`, `📐️budget/🧪️tests/🐍️.py`, `📐️budget/🧪️tests/🟦️.ts`.

## Tests

- New `🧪️tests/🥡️temporaries/` (`🟦️.ts`, `🔣️.json` corpus, `🐍️.py` hashlib oracle): corpus digests agree with the Python oracle; envelope and unit-cache agree on the width; real rustc: two units of one crate with the same `-C metadata`/`-C extra-filename` keep their own `.rcgu.o` in separate directories under the lane, and the same two compiles in one flat directory demonstrably overwrite each other. Before the fix the function has no per-unit directory (the two argument lists are equal), so the first assertion fails. 3 pass.
- `🧵️lane/🧪️tests/🟦️.ts` updated, 4 pass.
- `📏️path-envelope/🧪️tests/🟦️.ts`: 2 tests fail, identically with the new width set to 0 (pre-existing, message formatting in the test invocation); the budget test fails with `tracked-file-list-required` (needs `git ls-files` in a snapshot without `.git`), unrelated.

## Purge

Cache's own command (`--semio-unit-cache forget --crate <name> --root .cache/b/r/m/u`, local entries only) for every crate that had two same-slot misses with overlapping compile intervals: `semio_framework_value_control_reply` and 15 more from lane `qf3ff80` (`io_failure_owner`, `job_replacement`, `pack_json_canonical`, `value_clone_source`, `value_clone_source_lease`, `value_intrinsic`, `value_native_{clone_backing,clone_engine,cursor_backing,encoding,receiver_protocol,receiving_contract,receiving_frame,source}`, `value_retained_map`). The two corrupt unit directories of reply in lane `q7134ea` were removed so Cargo recompiled them. An rlib scan of that lane (one crate name with two crate hashes inside one archive) found no other corrupt archive (`hashbrown` in the `wit_*` crates is std's and crates.io's, legitimate). Copies already uploaded to the fleet before are not touched (the spool was empty; the breaker was down/denied during these compiles).

## Proof

`repo capacity run --memory=1800 --cpu=1 --jobs=1 -- repo run @semio-tech/os-plugin-describe-rs:build` ended exit 0, the prerequisite reported `"result":"built"`, `semio-os-kernel-dsl-derive` linked, and both rebuilt reply rlibs are consistent (`42f2`: `CseMpw965qjaR` definition and reference; `c78c`: `Cs37qsjAbOvnA` for both).

## Restart

`nohup sh pipeline-loop.sh k16 &` started after the fix (the k15 loop and its children were killed first).
