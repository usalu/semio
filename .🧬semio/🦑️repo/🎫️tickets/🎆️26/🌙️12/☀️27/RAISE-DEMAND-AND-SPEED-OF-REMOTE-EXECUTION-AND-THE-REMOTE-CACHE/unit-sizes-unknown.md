# 📏 Why offloaded units carry the 3,072 MB default

Read-only audit, 28 Dec 2026. Tags: **[read]** = code read, **[measured]** = counted from the logs or hints.
OFF = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload`
UC = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache`

## Answer in short

3,072 MB is `travel.unknownMegabytes` (schema instance line 1340) [read]. It is returned when the unit's own key has no
peak and no hint exists. The own key is empty because a peak is written only by a local compile that had a broker
(UC `📜️core.ts:477-479`) and by a successful remote run (OFF `🟦️.ts:357`). A unit that only ever queued never ran,
so it teaches nothing [read]. The sampler has no crate field, so the crates behind the 3,072 rows are not identified [measured].

## 1. Who writes a `.peak` file

- Local compiles: `writeUnitPeakV1` at UC `📜️core.ts:479` (and `📜️script.ts:487`) [read]. It runs only if `facts`
  exists (`facts=compilerBrokerOfV1(environment)?admitFactsV1(...)`, core.ts, broker env needed) and `ranMs` is set
  by the local compile callback (core.ts:254) [read]. The local `outcome.peakRssBytes` (core.ts:455) is otherwise unused [read].
- Units that ran on another machine: yes. The worker measures `run.meter?.peak()` (worker `🟦️.ts:613`) and returns it
  as auxiliary metadata `type.semio.dev/peak-memory-megabytes` (remote-execution `🟦️.ts:142-146`, worker `🟦️.ts:640`) [read].
  The requester reads it (OFF `🔌️client/🟦️.ts:180-181`) and stores it at OFF `🟦️.ts:357` with `tree=true` [read].
- Killed by a worker: `writeUnitPeakAtLeastV1` at OFF `🟦️.ts:350-351` [read].
- Restored from cache: no write. A hit returns at core.ts:447 (`served`); the entry's provenance only goes to the broker
  (core.ts:332) [read]. Only core.ts and script.ts call `writeUnitPeakV1` in UC [read].

## 2. Sharing between machines

- No. The `.peak` file sits in the requester's own cache root `c/<key>.peak` (admission `🚦️admission/🟦️.ts:292`) [read].
- The worker keeps no peak. Its measurement goes back only in the action result, to the requester [read].
- A fleet cache entry carries cost (`costMs`, core.ts:489-501), not peak [read]. Every machine learns alone [read].

## 3. The key and the profile rules

- Key = `<10 hex of profile hash>_<crate>` (`🪪️profile/🟦️.ts:42-45`) [read]. The hash covers opt-level, lto, codegen-units,
  debuginfo, target, target-cpu, target-feature, `;test=yes` and the kind (`🪪️profile/🟦️.ts:15-38`) [read].
- Not in the key: rustc version, toolchain, lane, machine, crate version [read]. A new version of a crate keeps its
  evidence; a profile change starts from nothing [read].
- `measured-other-profile` (`⚖️travel-peak/🟦️.ts:40-42`): it takes the largest other-profile value, then
  `if(other>0&&margin(other)>travel.unknownMegabytes)`. A value whose margin is at or below 3,072 is thrown away and
  the unit falls back to the hint or 3,072 (line 43) [read]. Yes: a small measured value from another profile loses.
- The margin is `ceil(x*1.25)`, clamped to [64, 16384] (policy `📐️policy/🟦️.ts:143-147`, schema 1334-1337) [read].
- Also 3,072 can be a real measurement: a linked unit with measured 1,229-2,457 MB gets `min(margin(2m), 3072)`
  (`⚖️travel-peak/🟦️.ts:35`), which is exactly 3,072 [read, arithmetic].

## 4. The hub

- `.peak` files and crates: not counted. The cache root is `<CAS root>/u` (`🚪️launch/🟦️.ts:133`; core.ts:69) [read].
  The CAS root is the store you excluded, so I did not open it.
- Hints (`~/Library/Caches/semio/host-capacity/cargo-peak-hints`, one file per package, no profile): 2,642 files [measured].
  <512: 320; 512-1024: 2,250; 1-2 GB: 33; 2-3 GB: 10; 3-6 GB: 22; >6 GB: 7; exactly 3,072: 5; median 630 MB [measured].
- Spread across profiles: not measurable without `.peak` files [not found].

## 5. Requesters at 3,072 MB (sampler.jsonl, 1,302 distinct unit keys)

- Units at 3,072 MB: 163 of 1,302 [measured]. This matches the 163 in the question. The 1,306 and 77/52 figures do not
  reproduce; the nearest values are 1,302 keys and 73 queued-only keys, 48 of them at 3,072 [measured].
- 115 of the 163 reached a worker; 48 were queued only [measured].
- Per requester (units / at 3,072 / share): g1-m17 299 / 115 / 38.5%; g1-m02 32 / 25 / 78.1%;
  g1-m21 566 / 22 / 3.9%; g1-m22 34 / 1 / 2.9%; the rest 0 [measured].
- Queued-only at 3,072: g1-m17 28, g1-m02 16, g1-m21 4 [measured].
- Sampler values: median 64 MB (the margin floor); 1,003 of 1,370 rows below 512 MB [measured].

## 6. Smallest changes, ranked by expected effect

1. Lower the non-linked default from 3,072 to the placement default 768 (schema line 1334), so kills self-correct
   (`killedFactor` 2, schema line 1339; kill write OFF `🟦️.ts:350`). Effect: largest, covers every non-linked
   unknown unit. Risk: a too-small size overfills a 16 GB worker; the worker refuses over-grants (worker `🟦️.ts:785-787`)
   and a kill costs one retry. Linked units keep their 3,072 floor, so the effect depends on their share, which the sampler does not show.
2. Drop the `>unknownMegabytes` gate on other-profile values (`⚖️travel-peak/🟦️.ts:42`), keeping the margin and
   a floor of 64. Effect: real sizes for crates measured under another profile. Risk: a debug profile
   underrates a release build; add a profile factor.
3. Write the local peak from `outcome.peakRssBytes` (core.ts:455) without the broker recall (core.ts:477-479).
   Effect: teaches the queued-only units after one local run. Risk: low; linked units need the linker rule
   (`⚖️travel-peak/🟦️.ts:35`) to stay safe.

## Not found

- `.peak` file counts, crate counts, profile spreads (store excluded).
- A crate or kind field in the sampler rows, so linked share is unknown.
- Whether hub workers have the broker environment that change 3 depends on.
