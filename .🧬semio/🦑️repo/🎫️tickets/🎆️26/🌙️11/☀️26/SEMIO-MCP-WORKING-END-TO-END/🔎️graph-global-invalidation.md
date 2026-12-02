# 🔎 Graph Global Invalidation Audit (read-only)

Scope: why round 2 of the project graph slice read forgot 1413 owners ("47 path(s) changed under the read, 1413 owner(s) forgotten", log `🗑️generated/gw-component-build10.txt`, about 11:15 CET). Read-only: no source file was changed, no git write command ran, no build ran.

Root of the graph tree: `/Users/ueli/Documents/semio`. Graph code: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/` (short: `G/`).

## Summary

- The full forget is the owner memo rule "a memo is forgotten when one of its rows names a moved path, or the listing of a moved path's parent directory". 1413 of 1413 memos matched, so the moved set touched a path or listing that every owner reads.
- No explicit root manifest changed inside the read window. `Cargo.toml` (08:50), `Cargo.lock` (08:45), `package.json` and `nx.json` (23:45), `📋️build-owners.json` (08:45) and `bun.lock` (23:45) are all older than the window. The taxonomy file (01:54) and the build policy (02:51) are older too.
- Changes inside the window (about 10:54 to 11:16, derived from the log's 1281 s mark at 11:15): `🌎️hub/Cargo.lock` created 10:55:48; graph generation sources rewritten 11:05:40 to 11:05:47; root `offload-reachable.json` modified 11:13:47; root `.gitignore` modified and the root directory itself touched 11:15:55.
- The likely trigger is the workspace root listing (`.`), touched by the `.gitignore` and `offload-reachable.json` writes, or a row that names `offload-reachable.json` or `.gitignore`. Neither file is a graph member, so both should never have forgotten anything. This is a hypothesis: I could not dump a memo's rows to confirm that every owner reads the root listing.
- The proposal is per-owner invalidation keyed on each owner's real inputs, with non-member files and directory mtimes excluded from the matcher. Details in section 4.

## 1. How changed paths map to forgotten owners

Pass boundary and the count in the log:
- `G/📥️load/♻️pass-reuse/🟦️.ts:37-41`: `boundary({round, moved})` calls `memo.evictReferencing(input.moved)`, emits `evicted` as "owner(s) forgotten" and `moved.length` as "path(s) changed". The text is the schema `G/📥️load/♻️pass-reuse/🧬️schema/🔣️.json:8`.
- Log wording: `G/🏡`-side `🏡️resident/🧬️schema/🔣️.json:2121` ("path(s) changed under the read, owner(s) forgotten"). The slice-pool worker maps `kind = moved`, `budget = evicted` (`🏡️resident/🏗️composition/🌐️host/👷️slice-pool/👷️worker.ts:55`).
- Eviction rule: `G/📥️inference/📦️project-nodes/♻️taken-memo/🟨️.mjs:38-42` drops every memo whose rows match `createPathRowMatcherV1(paths)`. That matcher (lines 11-14) matches a row whose `path` is in `moved`, or a `readdir` / `readdirNames` row whose `path` equals the parent directory of a moved path (`path.slice(0, lastIndexOf("/"))`).
- Confirmed by the test name `G/📥️load/🧲️membership-follow/🧪️tests`: "only the owner memos whose rows name a changed member or its parent listing are forgotten".

Inventory-level forget (the dirty set):
- `G/📥️load/🔁️inventory-rounds/🟦️.ts:36`: after a failed attempt, `ports.forget(early)` (pinned paths) and `ports.forget(paths)` forget only the owners that read a moved path. Owners that nobody read are named by their paths.
- The moved paths come from failures that name them: `G/📥️load/🧲️membership-follow/🟦️.ts:28` (a vanished or retyped member, or a directory that vanished between listing and read).

Membership (what counts as a member of the tree at all):
- `G/📁️workspace/🟦️.ts:128` `graphMemberPredicateV1()` reads `graphMembers` from the build policy (`🏗️build/🔣️policy.json`, key `graphMembers`): basenames `📋️project.json`, `Cargo.toml`, `package.json`, `go.mod`; `lockEcosystems: ["javascript"]` (only JavaScript lock files, no `Cargo.lock`); suffixes `.patch .feature .js .jsx .ts .tsx .cjs .cjsx .mjs .mjsx .cts .ctsx .mts .mtsx`. The policy's own description says: "every other file reaches inference only through observed facts, so adding or removing it cannot change the graph".
- `G/📁️workspace/🟦️.ts:136` (`buildGraphMembershipV1`) drops `.nxignore` and `nx.json` explicitly and hashes entries by type and mode, not by mtime. Directory mtimes do not enter the membership hash.

Global rules (things that invalidate all owners):
- `G/🕰️generations/🧵️edge-reads/🟨️.mjs:44`: `diffEnvironmentV1` returns `all: true` when `previous.taxonomy !== current.taxonomy`. The taxonomy digest is `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json` (`G/🧭️discovery/🟦️.ts:139`). This is the only real "all owners" rule of the environment. The taxonomy file was last changed at 01:54, outside the window, so it did not cause this forget.
- `G/🧮️derived-nodes/🟨️.mjs:385`: `dirtyNow.all = Boolean(dirty.overflow)`, an overflow of the change feed. Not seen in the log.
- `G/📥️inference/♻️revision/🟨️.mjs:31`: the implementation revision covers a fixed list of files, including `G/🕰️generations/🟨️.mjs`, `G/🕰️generations/🧬️schema/🔣️.json`, `G/🕰️generations/🌍️environment/🟨️.mjs`, the policies `🏗️build/🔣️policy.json` and `⚡️caching/🔣️policy.json`, the taxonomy, and the inference plugin sources (`G/📥️inference/🧭️script-inputs/...`). The revision hash also covers `services.sourceFiles` (line 44).
- `G/🔭️coverage/🟨️.mjs:49` and `G/🕰️generations/🟨️.mjs:457,464`: an implementation change (`manifestImplementation !== implementation`) voids coverage and makes the plan revalidate. This does not produce the "forgotten" count, which comes only from `evictReferencing`. It does make the next pass judge owners again.
- Owner-level job key (`G/📥️inference/📦️project-nodes/♻️taken-memo/🟨️.mjs:38-40`): a memo whose key differs is dropped as `evictedKey`, not as forgotten.

Unverified: which production code calls `reuse.boundary(...)`. A repo-wide search (excluding node_modules) finds `createPassReuseV1` only in tests and its definition. The log text does match the schema in this checkout, so a build I could not map to this source must produce it. I could not reproduce the exact 47-path list from the logs; the log names only the first changed path of the inventory round (`🌎️hub/…/Cargo.toml`).

## 2. Files changed around 10:50 to 11:16 (read-only `find`, mtimes)

Root and hub:
| Time | Path | Global? |
|---|---|---|
| 10:55:48 | `🌎️hub/` (dir) and `🌎️hub/Cargo.lock` (new file) | No. `Cargo.lock` is not a graph member (`lockEcosystems` is JavaScript only). Adds a listing change under `🌎️hub`. |
| 11:13:47 | `offload-reachable.json` (root) | Not a member. Changes the root listing. |
| 11:15:55 | `.gitignore` (root) and `.` (root directory mtime) | Not a member. `.` mtime means an entry was created, removed or renamed in root (atomic write). Changes the root listing. |

Graph implementation (inside the revision set):
- 11:05:40 to 11:05:47: `G/🕰️generations/🟨️.mjs`, `🟨️.d.mts`, `🧬️schema/🔣️.json`, `🧭️plan/🟨️.mjs`, `📖️documents/🟨️.mjs`, `🌍️environment/🟨️.mjs`, `🔀️merge/🟨️.mjs`, `🪡️edge-heal/🟨️.mjs`, `🧩️environment-components/🟨️.mjs`, `🌐️remote-exchange/🧳️portable/🟦️.ts`, `🔌️load/🟨️.mjs`. This changes the implementation revision.

Manifests and policies: none changed in the window (see summary for the mtimes).

Other changes: about 200 files changed in the window, mostly `✏️s/🔌️plugins/📕️norm/…/🧬️mutations/` fixtures, `🧰️framework/…/🏃️process/🏗️build/🌡️host-capacity/` tests, and `🧰️framework/…/🦀️.rs` sources. None are graph members or read by owner rows I could identify. They are noise for this question.

`git diff --stat` (read-only): `.gitignore` +2 lines, `offload-reachable.json` one line changed.

## 3. Is the global invalidation justified?

- Explicit root manifests (`Cargo.toml`, `Cargo.lock`, `package.json`, `nx.json`, `📋️build-owners.json`): not triggers. `nx.json` is excluded by membership. `package.json` is a per-owner config. `Cargo.lock` is not a member and is used only as a build-input closure row (`📁️workspace/🟦️.ts:91`), so a change should forget only owners whose closure row names it. `📋️build-owners.json` should go through the owner-registry diff (names and roots), not an "all" rule.
- Inference plugin sources under `📥️inference/`: a change to one plugin should forget only owners that plugin applies to, not everyone. Today every touched implementation file moves the revision, which voids coverage and revalidates every owner (`🔭️coverage/🟨️.mjs:49`).
- Policy JSONs: a change to `graphMembers` or `namedInputs` is genuinely global (it changes what is a member, and the job key of each owner). A change to a single named input should only affect owners that consume that input.
- Graph implementation files: these are global only when the emitted memo format changes. A change to a generation file that does not alter the memo format should not void owners.
- Root listing: not justified. A listing matcher should only fire for readdir rows whose directory's member entries changed. Non-member files and directory mtimes should never forget anyone.

Verdict: the 1413 forget is not justified for a root `.gitignore` or `offload-reachable.json` write, nor for a `Cargo.lock` under `🌎️hub`. The implementation revision change at 11:05 is a real global event, but under the current code it voids coverage and revalidates, and the "forgotten" count is produced only by the path matcher.

## 4. Proposed finest correct granularity

1. Membership filter first: drop changes to non-member files (`graphMemberPredicateV1()` false) from the moved set before the matcher runs. This removes `.gitignore` and `offload-reachable.json`, and `🌎️hub/Cargo.lock`, from the forget set. Unit-testable against `graphMembers`.
2. Directory listings by content, not mtime: a listing row (`readdir`, `readdirNames`) is invalidated only when the set of member entries of that directory changed (names and types). Directory mtime changes must not count. This removes the `.` (11:15:55) and `🌎️hub` (10:55:48) effects.
3. Lock files per package: for `Cargo.lock` compare the `[[package]]` entries (name and version) old against new; forget only owners whose closure row names `Cargo.lock` and whose resolved dependency set contains a changed package. A `bun.lock` change works the same way for JavaScript owners through `lockEcosystems`.
4. Inference plugins by declared applicability: each plugin declares the owner kinds and targets it applies to (e.g. Cargo plugin: Rust owners with `Cargo.toml`). A plugin change forgets only those owners. Keep the implementation revision for the cache identity, but do not let a plugin's revision change void coverage of owners it does not apply to.
5. Taxonomy and graph-member policy stay global (they change what every owner sees). Build-owner registry changes use the `names`/`roots` diff already computed in `diffEnvironmentV1`, not `all`.
6. Verify each rule with a test that counts forgotten owners: a change to `.gitignore` forgets 0; a change to one plugin forgets only its owners; a new `Cargo.lock` that adds no package forgets 0.

Open items (not verified here): which production caller invokes the pass boundary; the exact 47 paths; which owner rows read the workspace root listing (the one check that would confirm the hypothesis in the summary, by dumping one memo's rows from the owner-checkpoint store).
