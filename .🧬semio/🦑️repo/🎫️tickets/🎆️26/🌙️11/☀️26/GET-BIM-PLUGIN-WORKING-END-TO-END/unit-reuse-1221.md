# Why a restarted playground build recompiles almost everything (2026-12-21)

Reproduce the numbers with `python3 -I unit-reuse-1221-evidence.py` (read only).

## Cause 1, proven: published units are evicted before the next run

The unit objects live in the host store `/Users/ueli/.cache/semio/cas`. `repo cache cas status`:

- 3.9 GiB held, cap in force **4.75 GiB**, collection starts at 4.28 GiB and frees down to 3.56 GiB.
- Role `cache-host`, hard free-space reserve 24 GiB, partition `/` has 25.04 GiB free.
- The cap is `store + free - reserve` (`casEffectiveCapBytesV1`, `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗄️cas/🌡️partition/🟦️.ts`): 3.9 + 25.04 - 24, aligned down to 256 MiB, is 4.75 GiB.

Evidence:

- Capacity evictions on 12-21: 19.6 GiB in the compiler volume store (28 rounds) and 2.6 GiB in the repository store (6 rounds), against a 4.75 GiB cap.
- Lane `q399f50` (the killed run) published 291 units; 10 are still present. Lane `q86d680` published 529; 18 are still present. Lane `q98c1a0` published 530; 1 is still present.
- `q86d680` missed 154 keys that had been published before, 108 of them by `q399f50` with the identical key. Each lookup says `entryMissReasons: ["absent"]`.
- Example: `itoa`, key `1f000fffa4e5…`: published 11:40, evicted 12:26 (`reason: capacity`, `role: collector`), missed 16:06.

One playground run publishes more than the store may keep, so the least recently used entries, its own included, are gone on the next run.

## Cause 2, observed: some units come out with different bytes, which re-keys every dependant

An rlib extern enters the key of its dependant by the digest of its bytes (`📜️core.ts`, `digests.set`). A recompiled unit with other bytes therefore changes every key above it.

- Over all entries holding two or more manifests of one key: two measured (compiled here with provenance) outputs never differ (801 pairs); measured against unmeasured differ in 37 of 1707 pairs, unmeasured against unmeasured in 38 of 642.
- `semio_framework_value_control_contract` had identical keys (`8ba88eae`, `adf19a98`) in `q98c1a0` (compiled here) and `q399f50` / `q86d680` (offloaded to other machines). Its dependants saw extern digests `a1dd9afc` / `cc26acab` in the first and `6e157a39` / `74e8530e` in the other two. 282 of the 357 lookups of `q399f50` differ from `q98c1a0` only by such cascades.

Current multi-manifest examples with differing outputs: `semio_plugin_document_media` `958064be`, `semio_plugin_time_travel_panel` `d0278455`, `wasmtime_wasi` `bc3b08f5`, `semio_os_mcp_schema` `ebecbe02`.

## Ruled out

- **Snapshot path, snapshot id, `.cache/w/<hash>`**: keys are portable. Unchanged units have identical keys in runs hours apart, and the `roots` key component is equal. The one place a wrapper path enters is `env:RUSTC_WRAPPER` of build-script runs (6 per lane).
- **The component build does not look units up**: it does. Attempt `35b93a` (lane `g`, 16:47) logged 897 `remote-miss` and 926 `miss` / `publish`.
- **Reuse is only not counted**: `0 reused` is accurate. That attempt has no `hit` and no `remote-hit`. Of its 926 missed keys 105 had been published before (evicted); 821 were new keys.

## Proposed changes (none applied)

A build is running and both fixes change machine state or cache behaviour.

1. **Now, no code**: free space on `/`. Up to the proportional cap of the role, every GiB freed above the 24 GiB reserve is a GiB of cache. `.cache/b/r` holds 32 GiB, `.cache/b/d` 13 GiB, `/Users/ueli/.l/3f08/c` 7 GiB (snapshots). Freeing about 20 GiB raises the cap to about 24 GiB. Changing the role to `builder` alone would gain only about 1 GiB, because the machine's host free floor (22.75 GiB) then applies.
2. **Say it in the build**: when the cap in force is smaller than what the running build has published, the `[native-build]` progress line should state that the next run cannot reuse it, with both byte counts.
3. **Determinism**: while one differing pair is still in the store, compare its two `.rmeta` files byte for byte to find the machine-dependent content, then add the missing canonical rule in `📐️canon` or refuse to share such a unit.

## Unproven

- What differs inside the diverging outputs, and whether offload or fleet restore produced each unmeasured manifest.
- That the observed `value_control_contract` divergence is offload against local: it follows from placement in the event log and from dependant digests, but those two entries are evicted and cannot be compared.
- Why the 821 other component keys were new: source and feature edits since 12-20 are the likely reason, not checked.
- How many GiB one full playground run publishes (no per-run byte count is recorded).

No source file was edited and no test was run.
