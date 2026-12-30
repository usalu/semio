# Why g1-m02 publishes nothing (2026-12-22, read-only diagnosis, ~20:15 local)

Times: local = UTC+1; the replica log is UTC.

## 1. Cause

**The running daemon started "unsealed" at 09:33 local and can never leave that state.** It receives only and publishes nothing.

Proven:
- Log `~/Library/Logs/semio-fleet-replica.log`: 08:32:30Z `The loop made no progress for 1200 s in the lap publish; ending for the supervisor`; 08:33:06Z `This binary is not a sealed one of the store ...: the daemon only receives and publishes nothing`. No restart since (pid 58804).
- Code: `🏃️daemon/🦀️.rs:253` sets `replica.unsealed` when `sealed(store, digest)` is false; `🔄️engine-refresh/🛬️follow/🦀️.rs:62` `receive_only = own_retired || rebaseline_active || unsealed`; `🎣️tiers/🦀️.rs:735` `publish_ground_verdict` answers `unsealed`, and `publish_pass` returns without publishing.
- The seal **exists now**: store snapshot `v1/bootstrap/code/e13d499a.../sealed.json` names `bin/repo-darwin-aarch64` = `fb1d489bee6b...`, the running binary (same hash, snapshot dated 12-21).
- The source has a recheck every 60 s (`SealRecheck`), the running binary does not contain its texts ("The store now holds the seal", "leaves receive-only" occur 0 times; "not a sealed one of the store" 4 times). So the state is latched until the process restarts.
- Same pattern before: unsealed starts on 12-20 04:55Z and 12-22 01:34Z; publishing came back with a later start.
- Last published event: head `g1-m02_121_..._1797924745986` = 07:32:25Z = **08:32 local**.
- While receive-only and without a rebaseline marker, an inbound entry replaces a differing local file unless `rebaseline_edit_verdict` says `kept` (unpublished content newer than the head); replaced bytes go to `.cache/f/lost` (`🛬️engine-follow/🦀️.rs:450, 627`).

Inferred: the one-time check at 09:33 failed because the store read failed or was slow (start under disk pressure: "Free space is below the floor" 08:32:32Z). The function returns plain `false` on any read error; nothing logs why.

Separate, earlier problem (08:00-09:32 local): publish laps took 780-1213 s (07:02Z-08:12Z), so publication was already crawling. Cause not established (inferred: unbounded judging of a round against journal/git history on the NFS store). **It can return after the restart.**

**Not the cause:** the `repo test-file` check. It is run by the build-agent sidecar (pid 2235), not by the publish path. Its launcher refusal (18:55 local: live tree not promoted, "captured tree is incomplete or changed") only makes `fleet why-not-ready m02` say `refused by the launcher check (stage-held)`, which is worker readiness. No publish gate reads it. Also not the cause: binary unknown, rebaseline marker (absent), retirement ("no longer retired" 08:33:06Z), register lag (815 queued of ~1.29 M), sync switch (on).

## 2. Way back (not carried out)

1. Ordinary: read `repo replica status`; confirm the snapshot above still exists (only 1 of 18 snapshots with a seal holds this binary).
2. Ordinary (own files): settle the set in section 3 first, at least the `Cargo.lock` files. Let the compile queue finish (memory: swap 2.4 of 3 GiB used; the daemon reloads a 1.29 M row state).
3. **Intervention in the fleet service:** `launchctl kickstart -k gui/$(id -u)/tech.semio.fleet.replica`. There is no `repo replica restart` verb; `repo replica run --handover` by hand would also be an intervention (daemon outside launchd).
4. Ordinary: check the log after the new `started` line: no "not a sealed one" line, later `Published N change(s)`. If unsealed again, the store read failed again: repeat step 3 when the machine is calm.

Long term (code/release work): ship a native binary that contains `SealRecheck`, log why a seal check failed, and fix the multi-minute publish lap.

`repo replica confirm` (status asks for it: one stale put of g1-m10, inbound) is not needed for this and was not run.

## 3. What would be sent

Method: the 2906 paths logged "held-back" in `.cache/f/unpublished-edits.jsonl*` since 07:32Z, hashed now and compared with the newest head (all origins' journal segments and the logged winner). It is a sample of what the daemon noticed, not its exact queue ("? outgoing").

| group | files | sent? |
|---|---|---|
| no fleet head (new) | 2330 (2180 tickets, 81 framework, 69 s) | yes |
| differs, file newer than a foreign head | 470 | yes, on top of or merged with that head |
| differs from own head | 49 | yes |
| equals head | 29 | no |
| gone again (new files, no head) | 28 | no |

- **About 2850 files** (669 outside tickets), not all at once: windows of 256 paths, 2 s slices, plus walk and hot set. Order follows the sorted pending set and the tree walk; it cannot be chosen.
- 2081 of the new files were last written before 07:32Z (oldest 11-11): 1961 are in `tickets/26/09/09/PROCEDURAL-PLUGIN-END-TO-END`.
- Heads newer than the local file: **0**. What newer heads already replaced is in `lost` and is **not** resent.
- "Newer mtime" does not mean "based on the head". Of the 470: 187 `🦀️.rs`, **169 `Cargo.lock`**, 40 `🟦️.ts`, 28 `🔣️.json`, 10 `Cargo.toml`. Lock files rewritten by local builds around 20:07-20:12 would go over g1-server's versions of ~04:00. 1 of the 470 equals an earlier published version (the engine's stale checks should hold it). Head origins: g1-m04 187, g1-server 159, g1-m22 38, g1-m05 36, others 50.
- On resumption the engine merges or keeps the head on real clashes (the other side goes to `lost`).
- **Publishing a chosen set first is not supported.** `run` has no path option; `intend`, `quarantine` and `confirm` serve other purposes. The only lever is what differs in the worktree.

## 4. Risk to others

- Compilation: not verified (nothing was built; edit health has been `unchecked` since 12-10). The 669 non-ticket files hold no empty file, no conflict marker, no unparsable JSON or Python. They are mid-work edits of several agents, so assume some do not build; a partial set is visible to others while batches land.
- Deletions: **at most 40** paths have a live "put" head in the journals and are missing locally (upper bound: some may be unapplied incoming; snapshot-only untracked paths were not checked). 4 have an own head (generation2d `svg-file`, 12-19). 4 are git-tracked.
- The reverse case matters more: 2008 git-tracked files are missing here, almost all already deleted fleet-wide; 1960 of them in `tickets/26/09/09` (delete audit: 1961 deletes, `PROCEDURAL-3D-END-TO-END`). The 1961 new files of `PROCEDURAL-PLUGIN-END-TO-END` look like the other half of a rename (inferred from the equal counts): the fleet has the removal but not the new folder until publishing resumes.

### Missing locally with a live head
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H207/proof/g/🟨️.d.mts`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H207/proof/g/🟨️.mjs`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H207/proof/g/🔌️load/🟨️.mjs`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H207/proof/g/🪪️adoption/🟦️.ts`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H207/proof/g/🪪️adoption/🧪️tests/🟦️.ts`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H207/proof/g/🌐️remote-exchange/🟦️.ts`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H207/proof/g/🌐️remote-exchange/🧪️tests/🟦️.ts`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H207/proof/g/🌐️remote-exchange/🧪️tests/📡️wave-delta/🟦️.ts`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H207/proof/g/🌐️remote-exchange/🧪️tests/📇️evidence/🟦️.ts`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H207/proof/g/🌐️remote-exchange/🧪️tests/🔭️scope/🟦️.ts`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H207/proof/g/🌐️remote-exchange/🧪️tests/📥️newer-complete/🟦️.ts`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H207/proof/g/🌐️remote-exchange/🧪️tests/📦️closure-shards/🟦️.ts`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H207/proof/g/🌐️remote-exchange/🧪️tests/🧹️lost-leaves/🟦️.ts`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H207/proof/g/🌐️remote-exchange/🧪️tests/🧲️closure-leaves/🟦️.ts`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H207/proof/g/🗃️file-ports/🟨️.d.mts`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H207/proof/g/🗃️file-ports/🟨️.mjs`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H207/proof/g/🔖️journal/🟨️.d.mts`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H207/proof/g/🔖️journal/🟨️.mjs`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H207/proof/g/🧬️schema/🔣️.json`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H207/proof/g/🤝️whole-gate/🟦️.ts`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/🧰️scripts/H207/proof/g/🤝️whole-gate/🧪️tests/🌍️machines/🟦️.ts`
- 11-29 g1-m04 `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️budgets/📥️snapshot-exchange-laws/🦀️.rs`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/wave-1127/proof-slots/slot-2/owner`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/wave-1127/proof-slots/slot-3/owner`
- 11-29 g1-m04 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION/wave-1127/proof-slots/slot-4/owner`
- 11-30 g1-m04 `🧰️framework/🛍️products/💻️os/🔨️modules/🗣️dsl/✨️derive/🗂️schema-document-index.json`
- 12-01 g1-m04 `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🔒️close-terminal/🦀️.rs`
- 12-02 g1-m04 `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📥️staging/🔒️close-ladder/🦀️.rs`
- 12-11 g1-m01 `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧾️blockers/🧫️fixtures/minimum-wait.json`
- 12-11 g1-m01 `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧾️blockers/minimum-wait.test.ts`
- 12-11 g1-m03 `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️10/CREATE-LARGE-LANGUAGE-MODELS-FINGER-BUNG-ASSIGNMENT/📌️important/📝️.md`
- 12-11 g1-m10 `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛫️encoding/🫳️borrowed/record.rs`
- 12-11 g1-m10 `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛫️encoding/🫳️borrowed/text-source.rs`
- 12-11 g1-m10 `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛫️encoding/🫳️borrowed/token.rs`
- 12-11 g1-m10 `🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛫️encoding/🫳️borrowed/tree.rs`
- 12-11 g1-m03 `🧰️framework/🔨️modules/🗺️surface/🎨️paint/📦️packages/🦀️rust/📜️script.ts`
- 12-19 g1-m02 `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️svg-file/📄️document/🦀️.rs`
- 12-19 g1-m02 `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️svg-file/📄️document/🧪️tests/🔣️.json`
- 12-19 g1-m02 `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️svg-file/📄️document/🧪️tests/🦀️.rs`
- 12-19 g1-m02 `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️svg-file/📄️pages/🦀️.rs`

### Newer-than-foreign-head files outside `Cargo.lock` (first 60 of 301)
- g1-m05 `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/💡️inferences/📐️geometry/〰️brep-curve/🔣️.json`
- g1-m22 `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/〰️analytic-curves/🦀️.rs`
- g1-m05 `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/〰️brep-curve/🧪️tests/🔬️unit/🟦️.ts`
- g1-m04 `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/🔬️unit/📐️original-faces.rs`
- g1-m04 `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs`
- g1-m04 `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🖊️dwg/🔖️ac1018/✳️any/🦀️.rs`
- g1-m04 `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🦀️.rs`
- g1-m04 `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🔍️intersection-evaluation-and-measure/🦀️.rs`
- g1-m05 `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🗂️catalogue/🧪️tests/🔬️unit/🟦️.ts`
- g1-m04 `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/📏️measure-utilities-and-io/🦀️.rs`
- g1-m22 `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🦀️.rs`
- g1-m04 `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧩️component/🔣️.json`
- g1-m05 `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📝️text/📸️snapshot/🗂️catalogue/🧪️tests/🔬️unit/🦀️.rs`
- g1-m04 `🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/🧩tessellation/🧊️face-meshing/🦀️.rs`
- g1-m22 `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧾️register-operators/📐️measurement-utility-and-topology-operators/🦀️.rs`
- g1-m04 `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🏗️solid-topology/🛤️wire-recipe/🦀️.rs`
- g1-m04 `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🔍️intersection-evaluation-and-measure/✂️line-intersections/🦀️.rs`
- g1-m04 `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🗂️catalogue/🔣️.json`
- g1-m05 `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/🧱️mesh-support/🦀️.rs`
- g1-m04 `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🗂️catalogue/🔣️brep-curve.json`
- g1-m05 `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🖼️drawing-bridge/🦀️.rs`
- g1-m04 `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/⏱️operation-jobs/🦀️.rs`
- g1-m04 `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧠️native-registry/⏱️operation-jobs/🦀️.rs`
- g1-m22 `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧪️tests/🔬️unit/🦀️.rs`
- g1-server `✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🖊️dwg/🔖️ac1018/✳️any/🦀️.rs`
- g1-m17 `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🖊️dwg/🔖️ac1024/✳️any/🦀️.rs`
- g1-server `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📥️import/🦀️.rs`
- g1-m21 `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🦀️.rs`
- g1-m21 `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧠️session-core/🦀️.rs`
- g1-m04 `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧰️operator-registration/🦀️.rs`
- g1-m04 `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🔌️brep-kernel-implementation/🦀️.rs`
- g1-m04 `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🦀️.rs`
- g1-m04 `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧠️native-registry/🛤️polygon-wire-publication/🦀️.rs`
- g1-m04 `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧠️native-registry/🧮️spline-construction/🪡️grid-fit/➿️curve/🦀️.rs`
- g1-m04 `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧬️kernel-contract/🦀️.rs`
- g1-m04 `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧬️kernel-contract/🧭️operation/🦀️.rs`
- g1-m04 `🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🔖️contract/📐️pattern-placement/🦀️.rs`
- g1-m04 `🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🔖️contract/🦀️.rs`
- g1-m04 `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/📐️dxf/🔖️r12/✳️any/🦀️.rs`
- g1-m04 `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🗺️gismap/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🖊️dwg/🔖️ac1018/✳️any/🦀️.rs`
- g1-m04 `🧰️framework/🔨️modules/◻️2d/🧪️tests/🎚️config/🟦️.ts`
- g1-m04 `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/↔️offset/🦀️.rs`
- g1-m04 `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/↔️offset/🧪️tests/🔬️unit/🦀️.rs`
- g1-m04 `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🧪️tests/observation-deadline.json`
- g1-m04 `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧭️replica/🧪️tests/observation-deadline.test.ts`
- g1-m04 `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/〰️analytic-curves/🧊️deconstruct/🦀️.rs`
- g1-m04 `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/〰️analytic-curves/🧾️topology-output/🦀️.rs`
- g1-m22 `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🧾️register-operators/🔍️intersection-and-evaluation-operators/🦀️.rs`
- g1-m04 `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🔀️boolean-transform-and-copy/🦀️.rs`
- g1-m04 `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🩺️healing-exchange-and-tessellation/🦀️.rs`
- g1-m04 `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🎨️blend/🦀️.rs`
- g1-m04 `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🌀️mutate-procedural-2d-1/🐍️.py`
- g1-m04 `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🌀️mutate-procedural-2d-1/🥒️.feature`
- g1-m14 `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/👁️evaluation/🦀️.rs`
- g1-m04 `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🔣️.json`
- g1-m04 `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🟦️.ts`
- g1-m22 `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🦀️.rs`
- g1-m04 `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🔗️sources/🟦️.ts`
- g1-m04 `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🧪️tests/🟦️.ts`
- g1-m20 `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧬️schema/🔣️.json`

## 5. Making the outgoing set safe (added ~21:00 local; no restart, kill or tree-changing git)

The fleet keeps changing while this is measured (g1-m22 wrote flow drawing files until 20:35); re-check before publishing. Until a restart, newer fleet heads can still replace held edits.

### 5.1 Where we would undo someone's work

Test: three-way against the newest common version found (journal history, else previous commit): are the other machine's added lines in our file, did its removed lines come back.

**Reconcile before publishing**
- `🧰️framework/🔨️modules/◻️2d/📝️text/🧪️tests/⚓️alignment/🥒️.feature`, `.../⚓️alignment/🟦️.ts`, `🧰️framework/🔨️modules/◻️2d/📝️text/🧪️tests/🧫️fixtures/⚓️alignment/🔣️.json`: g1-m04 (12-20 13:48) added an anchor × baseline placement scenario; ours (15:00) has an authored-fonts scenario instead, the placement one is gone.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔄️dxf/🔖️r12/✳️any/🦀️.rs`: g1-m17 (20:03) added style carry-over; ours (written 20:06) lacks 32 of 68 added lines. It states the same features (colour, width, SOLID) in its own code; equivalence not verified.

**Their lines disappear, apparently on purpose (our behaviour change; owner to confirm)**
- generation3d `〰️brep-curve/🔣️.json` (g1-m05): 4 clamping cases replaced by 4 refusal cases (same count, 39).
- `🧊️3d/🥽️mesh/📄️document/🔺️polygon-triangulation/🦀️.rs` (g1-m04): hole bridging replaced by mesh-engine face triangulation. `🏗️mesh-engine/🚪️io/📝️text/🦀️.rs`: fan triangulation replaced likewise.
- `🌊️flow/🖍️drawing/🧱️kernel-impl/🦀️.rs` (g1-m22 16:32): boolean operand code moved to `🔀️boolean/🦀️.rs`.
- generation2d `👁️evaluation/🦀️.rs` (g1-m14): preview envelope replaced by typed evaluation errors. generation2d connect-synapse/delete-widget inverse and diff (g1-m05): refusal handling added.
- `⚙️engine/🔍️intersection-evaluation-and-measure/✂️line-intersections/🦀️.rs` (g1-m04): `original_curve_*_contacts` renamed to `_hits`. **`✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/🧠️semio/🌊️session/🧠️session-core/🦀️.rs` lines 944 and 977 still call `kernel.original_curve_*_contacts`, which no longer exist: likely compile error (not built).**

**Cannot be proven (no common version; ours reads as a rewrite)**: absent lines / lines of the other: mass-properties `📍️face-edge-and-solid-distance` 69/136, companion tests of mass-properties 35/57 and intersect 28/51, generation3d `📤️export/📐️stl.ts` 21/38, `observation-deadline.json` 1/3.

**Also**: g1-m22 changed `tickets/26/09/09/PROCEDURAL-3D-END-TO-END/node-graph-fit-oracle.py` at 20:10 (after our rename). Our copy under `PROCEDURAL-PLUGIN-END-TO-END` lacks that change; publishing does not undo it, but the two copies diverge.

### 5.2 The 301 files (470 minus 169 `Cargo.lock`) by area

| area | files |
|---|---|
| 3d / brep / mesh | 97 |
| flow | 52 |
| generation3d | 34 |
| generation2d | 28 |
| library caching | 12 |
| stdio drawing | 12 |
| 2d | 11 |
| native-build | 8 |
| other framework (process 8, library 7, geometry 5, value 3, infinite, pack, plugin, dsl, manifest, neural 1 each) | 29 |
| other s (stdio non-drawing 8, gis 5, spatial-kernel 3, raster 1) | 17 |
| hub | 1 |

Other areas, looked at separately (47): no case of an undone change found.
- host-capacity and `🧰️tools/🏃️run` (written 18:19) differ from the fleet because they add `localUnitMegabytes`, a compile-health fix of this Mac (`recompile-cause-1222.md`, `recompile-patches/4-host-capacity.patch`); the 14 test cases of the other side are all present.
- GIS / raster dwg/dxf (15:15) follow an API rename (`encode_world_drawing`).
- `📏️layout.json` flipped between machines and matched the head again at 20:43.
- The rest differ by at most a few lines of their committed version with nothing of the other change missing that was found.

Limits: 49 of the 301 files have only one committed version and no other version in the journals, so no common version exists; where their absent share was 20 % or more they are listed above, for the rest nothing can be said. Line-based; no semantic or compile check.

### 5.3 Deletions (40 paths): nothing put back

No path turned out to be an accident. 33 of the 40 have no blob in the store any more.
- Intended, ours (4): generation2d `✏️editor/📤️svg-file/📄️document/{🦀️.rs,🧪️tests/🔣️.json,🧪️tests/🦀️.rs}`, `📄️pages/🦀️.rs` (`generation2d-fix-export.md`: retained rectangle writer deleted).
- Removed long ago by the fleet (committed history, not in HEAD) (8): dsl `🫳️borrowed/{record,text-source,token,tree}.rs`, `close-ladder`, `close-terminal`, `schema-document-index.json`, puzzle `📥️snapshot-exchange-laws`.
- Moved (2): host-capacity `🧾️blockers/minimum-wait.test.ts` and fixture → `🧪️tests/⏳️minimum-wait/`.
- No longer referenced (1): surface paint `📜️script.ts`.
- Old ticket scratch of g1-m04/g1-m03, parent folders absent (25): 3 `proof-slots/*/owner` (committed deletion), 21 `🧰️scripts/H207/proof/g/**`, 1 empty `📝️.md` (12-11). For H207 and the `📝️.md` who removed them is **not proven**; they were never committed. Left alone (no blob, or empty).

Whether the daemon would publish any of these as a delete depends on its register, which was not read.

### 5.4 Renamed ticket: complete

All 1961 paths of `PROCEDURAL-3D-END-TO-END` (git index) exist under `PROCEDURAL-PLUGIN-END-TO-END`: 1960 byte-identical, `🎫️ticket.json` differs (renamed title; `client`, `llm`, `note` fields gone, 2654 → 2070 bytes). Old 38,370,101 bytes; the new folder holds 1968 files / 38,491,146 bytes, the 7 extra being `🗑️generated` and `.cache` files.

### 5.5 Other

- `Cargo.lock`: no action, as instructed.
- Blocker filed: `g1-m02-313` (replica, degrading): seal check latches receive-only; publish laps of 13-20 minutes before.
- Housekeeping: temporary scripts of this diagnosis went to the shared session scratchpad root (`a.py` … `i.py`, some `.json`); files of the same names from other agents there may have been overwritten.

## 6. Last steps (~21:45 local)

- **Carried over:** g1-m22's change of `node-graph-fit-oracle.py` (12-22 20:10) into the copy under `PROCEDURAL-PLUGIN-END-TO-END` (its base was byte-identical to our copy). It is the only event of another machine on the old folder since our rename (all journals); the other 1961 events there are our deletes.
- **`check-outgoing.py`** (this folder): `python3 -I check-outgoing.py`, read-only, 3-5 minutes, prints only problems; `--accept PATH` records a reviewed finding until the file or its head changes. `check-outgoing-reviewed.json` holds the 40 reviewed deletions.
- Last run: 81 findings: 53 `LACKS-THEIRS` (sorted by share; any absent line counts, so most are our own rewrites: review, then accept), 8 `NO-COMMON-VERSION`, 19 `HALF-ARRIVED` (all in files as received from other machines: cad catalog from g1-m16, draw from g1-m10, bim from g1-m15, renderer and others), 1 `DELETION` (`tickets/26/11/23/ARCHITECTURE-COURSE-REDEPLOY-READINESS/ui/con.mjs`, git-tracked, no journal head).
- The check is textual: it resolves relative paths in Rust, TypeScript and Cargo manifests only, and compares lines.
- Shared scratchpad: `a.py` to `h.py` existed before this diagnosis (created 04:58-14:35) and were overwritten by its temporary scripts.

## 7. Outside our own areas settled; 2D and 3D worklists (~22:00 local, from `🗑️generated/outgoing.txt` of 21:14)

### 7.1 Outside findings: nothing needed merging

| file | result |
|---|---|
| `♾️infinite/🌍️world/🧵️interaction/⚙️authority-core/🦀️.rs` | resolved by the fleet: g1-m16 (21:12) republished the behaviour g1-m21 had taken back; ours equals that head |
| dsl schema index `🀄️wfc.json` | ours equals g1-m20's head (21:11) and matches the sources here (159 entries, none missing, the 5 `restrict-*` mutations exist). g1-m16's variant lacks them; the two machines keep overwriting each other |
| `GET-CAD-PLUGIN-WORKING-END-TO-END/consistent-stage.py` | equals g1-m16's head of 21:12 |
| `♾️infinite/🎲️board/.../🔬️engine-unit` | the "other change" is a 12-20 re-announcement of committed content (12-09); ours adds a test and one import |
| `📐️geometry/🔺️triangulation/🦀️.rs` | same kind (content of 10-26); ours adds typed refusals |
| `◻️2d/🧪️tests/🎚️config/🟦️.ts` | same kind (12-09); ours adds the drawing-contract test, no committed entry is missing |
| `🖨️raster/.../dwg/🔖️ac1018` | theirs is the module path, kept; ours renames to `decode_world_drawing`, which exists |
| `📐️step/.../📐️geometry/🧪️tests/🔬️unit` | committed content kept; ours moves to `import_step_in` and adds tests |
| `checkout-test/.../observation-deadline.json` | ours replaces one case by two on top of content committed 12-20 |
| `💡️declared-inference/.../Cargo.toml` | ours is right: `remodeling-model` lives in `🧬️schema/📸️snapshot`; the fleet head still names the old path |

No file was changed for these.

**`ARCHITECTURE-COURSE-REDEPLOY-READINESS/ui/con.mjs`: put back** (`git show HEAD:` content, object id equal). It is committed since 12-21 00:17, but no journal and not the newest snapshot (g1-m18) knows it (38 of 39 committed `ui/` files are there). The folder has not changed here since 12-19 14:52, before that commit, and no delete audit names it: nobody here removed it after that; why it never arrived is not established. It will be published as a new file.

**Half-arrived** (all files as received from others, nothing to merge): 17 of 19 still lack referenced files at this moment: 🌊️flow, 🏙️bim, 🏪️store, 📐️cad, 📚️library, 📺️renderer, 🖍️draw, 🖱️ui.

### 7.2 host-capacity, run tool, library caching (left untouched, for the agent that changed them)

- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🧪️tests/🛰️offload-grant/🧫️cases.json` — 100%; 9 of 9 lines of g1-m04 12-20 08:17 absent, 0 of 0 back
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🟦️.ts` — 62%; 5 of 8 lines of g1-server 12-22 07:33 absent, 0 of 0 back
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧭️run/policy.rs` — 50%; 1 of 1 lines of g1-m04 12-20 11:02 absent, 0 of 1 back
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🧱️component/🟦️.ts` — 50%; 1 of 1 lines of g1-m15 12-22 05:33 absent, 0 of 1 back
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🧪️tests/🛰️offload-grant/🐍️oracle.py` — 33%; 2 of 5 lines of g1-m04 12-20 08:17 absent, 0 of 1 back
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🦀️cargo-grant/🧪️tests/🛰️offload-grant/🟦️.ts` — 15%; 2 of 10 lines of g1-m04 12-20 08:17 absent, 0 of 3 back
- `🧰️framework/🔨️modules/🏃️process/🧰️tools/🏃️run/🟦️.ts` — 8%; 1 of 9 lines of g1-m04 12-20 12:39 absent, 0 of 4 back
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🧪️tests/🟦️.ts` — 6%; 1 of 10 lines of g1-m04 12-20 13:00 absent, 0 of 6 back
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🚦️admission/🐍️.py` — 6%; 1 of 1 lines of g1-m04 12-20 13:30 absent, 0 of 17 back
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🔏️key/🔗️sources/🟦️.ts` — 3%; 1 of 27 lines of g1-m04 12-20 13:00 absent, 0 of 5 back
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧪️tests/🚦️admission/🔣️.json` — 1%; 5 of 671 lines of g1-m04 12-20 13:30 absent, 0 of 76 back

### 7.3 2D list

- `✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🌀️generation2d/🧪️tests/📚️examples/🟦️.ts` — 78%; 28 of 35 lines of g1-m04 12-20 11:29 absent, 0 of 1 back
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs` — 50%; 1 of 1 lines of g1-m05 12-11 11:04 absent, 0 of 1 back
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🗑️delete-widget/↩️inverse/🟦️.ts` — 50%; 1 of 1 lines of g1-m05 12-11 10:57 absent, 0 of 1 back
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🚪️io/📤️export/🧵️serializers/🗿️artifacts/🔄️dxf/🔖️r12/✳️any/🦀️.rs` — 44%; 32 of 68 lines of g1-m17 12-22 20:03 absent, 0 of 5 back
- `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🧱️kernel-impl/🦀️.rs` — 39%; 42 of 88 lines of g1-m22 12-22 16:32 absent, 0 of 19 back
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️svg-file/🦀️.rs` — 33%; 1 of 2 lines of g1-m04 12-20 11:30 absent, 0 of 1 back
- `🧰️framework/🔨️modules/◻️2d/📝️text/🧪️tests/⚓️alignment/🥒️.feature` — 19%; 6 of 23 lines of g1-m04 12-20 13:48 absent, 0 of 9 back
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔗️connect-synapse/↩️inverse/🦀️.rs` — 17%; 1 of 3 lines of g1-m05 12-11 10:56 absent, 0 of 3 back
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔗️connect-synapse/🔺️diff/🦀️.rs` — 17%; 1 of 4 lines of g1-m05 12-11 10:56 absent, 0 of 2 back
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🗑️delete-widget/🔺️diff/🦀️.rs` — 17%; 1 of 4 lines of g1-m05 12-11 10:57 absent, 0 of 2 back
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🗑️delete-widget/↩️inverse/🦀️.rs` — 14%; 1 of 4 lines of g1-m05 12-11 10:57 absent, 0 of 3 back
- `🧰️framework/🔨️modules/◻️2d/📝️text/🧪️tests/⚓️alignment/🟦️.ts` — 10%; 7 of 48 lines of g1-m04 12-20 13:48 absent, 0 of 25 back
- `🧰️framework/🔨️modules/◻️2d/🧱️regions/🦀️.rs` — 2%; 1 of 46 lines of g1-m04 12-20 11:02 absent, 0 of 3 back
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🧬️mutations/🗑️delete-widget/🚫️removes/📸️snapshot/➡️after/🔣️.json` — no base; lacks 6 of 27 lines of g1-m05 12-11 11:04
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🗑️delete-widget/🔺️diff/🟦️.ts` — no base; lacks 3 of 6 lines of g1-m05 12-11 10:57
- `🧰️framework/🔨️modules/◻️2d/📝️text/🧪️tests/🧫️fixtures/⚓️alignment/🔣️.json` — no base; lacks 9 of 21 lines of g1-m04 12-20 13:48

### 7.4 3D list

- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🥽️mesh-workbench/🖼️assets/🥽️mesh-workbench/🗣️.dsl.semio` — 50%; 1 of 1 lines of g1-m05 12-11 16:07 absent, 0 of 1 back
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/✂️brep-intersect/🦀️.rs` — 50%; 1 of 1 lines of g1-m05 12-11 16:07 absent, 0 of 1 back
- `🧰️framework/🔨️modules/🧊️3d/🥽️mesh/📝️journal/🏗️gestures/🦀️.rs` — 50%; 1 of 1 lines of g1-m04 12-20 12:18 absent, 0 of 1 back
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/⏱️operation-jobs/🦀️.rs` — 33%; 0 of 0 lines of g1-m04 12-20 12:18 absent, 1 of 3 back
- `🧰️framework/🔨️modules/🧊️3d/🥽️mesh/📄️document/🔺️polygon-triangulation/🦀️.rs` — 24%; 4 of 7 lines of g1-m04 12-20 12:18 absent, 0 of 10 back
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/📦️mesh-io/🧪️tests/🔬️unit/🔣️import-rollback.json` — 20%; 1 of 5 lines of g1-m04 12-20 07:50 absent, 0 of 0 back
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🔀️boolean-transform-and-copy/🦀️.rs` — 20%; 2 of 7 lines of g1-m04 12-20 12:18 absent, 0 of 3 back
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/💡️inferences/📐️geometry/〰️brep-curve/🔣️.json` — 19%; 15 of 80 lines of g1-m05 12-11 11:02 absent, 0 of 0 back
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🔍️intersection-evaluation-and-measure/✂️line-intersections/🦀️.rs` — 18%; 6 of 15 lines of g1-m04 12-20 09:52 absent, 0 of 18 back
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/✂️intersect/🏄️surface-surface/✈️plane-pairs/🦀️.rs` — 12%; 5 of 42 lines of g1-m04 12-20 07:50 absent, 0 of 0 back
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/📏mass-properties/🔁️loop-areas-and-volume-moments/🦀️.rs` — 12%; 2 of 8 lines of g1-m04 12-20 09:52 absent, 0 of 8 back
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/➡️sweep/🧪️tests/🔬️unit/🦀️.rs` — 7%; 1 of 14 lines of g1-m04 12-20 07:50 absent, 0 of 0 back
- `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/📐️geometry/〰️brep-curve/🧪️tests/🔬️unit/🟦️.ts` — 5%; 7 of 129 lines of g1-m05 12-11 11:05 absent, 0 of 1 back
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🔀️boolean/🦀️.rs` — 5%; 1 of 7 lines of g1-m04 12-20 12:18 absent, 0 of 14 back
- `🧰️framework/🔨️modules/🏗️mesh-engine/🚪️io/📝️text/🦀️.rs` — 4%; 4 of 53 lines of g1-m04 12-20 11:02 absent, 0 of 61 back
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧱️primitive-and-curve-constructors/🦀️.rs` — 4%; 2 of 45 lines of g1-m16 12-22 21:09 absent, 0 of 0 back
- `✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/🔪️booleans-and-transforms/🦀️.rs` — 1%; 2 of 11 lines of g1-m04 12-20 12:15 absent, 0 of 132 back
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/🧩tessellation/🧪️tests/🔬️unit/🟦️.ts` — 1%; 1 of 98 lines of g1-m04 12-20 07:50 absent, 0 of 1 back
- `✏️s/🧑‍💻dev/🎭️variants/🌀️procedural/🧭️journeys/🧊️generation3d/🧪️tests/📤️export/📐️stl.ts` — no base; lacks 21 of 38 lines of g1-m04 12-20 11:29
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/✂️intersect/🧪️tests/🥣️companion/🦀️.rs` — no base; lacks 28 of 51 lines of g1-m04 12-20 07:50
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/📏mass-properties/📍️face-edge-and-solid-distance/🦀️.rs` — no base; lacks 69 of 136 lines of g1-m04 12-20 09:52
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/🧩tessellation/⏱️tessellation-job/🦀️.rs` — 0%; 2 of 470 lines of g1-m04 12-20 09:52 absent, 0 of 5 back
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/🧪️tests/🥣️companion/🦀️.rs` — no base; lacks 35 of 57 lines of g1-m04 12-20 09:52
- `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🎨️blend/🦀️.rs` — 0%; 1 of 21 lines of g1-m04 12-20 12:18 absent, 0 of 1038 back

Notes from the earlier review (5.1) that apply to these lists: the `⚓️alignment` trio and the drawing `dxf/r12` exporter are the two to reconcile; `kernel-impl` moved code to `🔀️boolean`; brep-curve cases, polygon/OBJ triangulation, line intersections and the generation2d mutations are deliberate behaviour changes to confirm; `spatial-kernel/.../session-core` (lines 944, 977) calls the renamed `original_curve_*_contacts`.
