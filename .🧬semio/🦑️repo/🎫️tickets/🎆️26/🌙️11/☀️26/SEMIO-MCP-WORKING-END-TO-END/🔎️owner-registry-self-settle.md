# 🔎️ Owner Registry Self-Settle (BUILD_OWNER_REGISTRY_INCONSISTENT)

Code root `BUILD` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`.

## Problem

A peer adds a crate (`semio-s-artifact-stdio-binary-editor`) without a row in `📋️build-owners.json`. A read of a held snapshot used to refuse at once (`BUILD_OWNER_REGISTRY_INCONSISTENT`) and ask for `repo ./📜️script.ts verify build-owners sync`, by hand, for every new crate of every agent.

## Rows are derivable from manifests (verified in `syncOwnerRegistry`)

A row is `{name, root, manifest, packages}`: name from the manifest (`[package] name` or `project.json` name), root = its directory, manifest = its path, packages = the `package.json` name beside it when no other row has it. `syncOwnerRegistry(..., additionsOnly)` already derives exactly that and a removal needs only absence of root or manifest (and git not tracking it).

## Fix

- `BUILD/🕸️graph/🧾️registry-consistency/🟦️.ts`: `settleOwnerRegistryRows(registry, tree, policy)` derives pure removals (row whose manifest vanished and is untracked) first, then pure additions (`syncOwnerRegistry` additions only); renames, relocations and package edits are never settled; the registry reader throws on conflicting identities. `publishSettledOwnerRows(root, delta)` applies the same delta to the live file under the registry lock and `updateBuildOwnerRegistryV1`'s compare-and-swap (the file is replaced only while it still holds the bytes read, else the delta is re-applied to the new bytes): a row is added only if the live tree still holds its manifest under that name and no live row takes the name/root; a row is removed only if it is byte for byte the derived row and its manifest is still gone and untracked. A peer's rows and edits are therefore never clobbered. A shared `insertOwnerRow` replaced the local `place`.
- `BUILD/🕸️graph/📥️inference/🔎️owner-discovery/🟨️.mjs` (+ `.d.mts`, `🟨️.mjs`, `🟨️.d.mts` of `📥️inference`): `settleBuildOwnerRegistrySourceV1(sourceRoot, text|undefined)`; `readBuildOwnerRegistrySourceV1` answers the settled text for that snapshot root (all reads of the read, pinned or current), the snapshot files are never written.
- `BUILD/🕸️graph/📥️load/🧭️registry-follow/🟦️.ts`: on a registry fault of a snapshot read, `settleSnapshotOwnerRegistryV1` derives the delta from the snapshot, installs it for the read, publishes it live (failure or lost race never fails the read; it is named in the progress JSON), clears the pinned authority and retries, spending the one round budget. Nothing derivable (including a conflicting identity, an invalid registry) refuses as before, now with the explanation computed on the snapshot's registry. The override is removed when the read ends. Live (non-snapshot) reads are unchanged.
- `BUILD/🕸️graph/🧬️schema/🔣️.json` `OwnerRegistrySettled`: bilingual progress line, e.g. `Owner registry settled from the snapshot: added a, removed none, published to the workspace: yes. | Eigentümerregister aus dem Schnappschuss abgeglichen: hinzugefügt a, entfernt keine, im Arbeitsbereich veröffentlicht: ja.`, followed by the `[graph-repair]` JSON line (`registry:"settled-from-snapshot"`, `added`, `removed`, `published`).

## Tests

`BUILD/🕸️graph/📥️load/🧭️registry-follow/🧪️tests/`: `🔣️.json` (7 cases: live has the row; neither has it; cut has it; peer row survives; vanished crate row removed; conflicting identity refuses and writes nothing; crate lost live meanwhile gets no live row), independent oracle `🐍️.py` (outcome, attempts, added/removed, live rows), `🟦️.ts` (fixture tests, line test, publication test). The old tests that demanded "never writes live" were replaced by these.

## Follow-up: build 7 `Original build owner registry changed before source consumption`

Cause: my self-settle, not a peer. The service log of build 7 shows the settle (`added @semio-tech/value-derive-root-rs, published … yes`, round 1). After it, the read was admitted with the settled registry (override of `readBuildOwnerRegistrySourceV1`), but the source boundary of the graph discovery (`🧭️discovery/🟦️.ts:64`, also `:110` and `🤝️prefetch/🟦️.ts:34`, and the config read at `owner-discovery:193`) reads the registry through `pinnedAuthorityReadV1(join(root,"📋️build-owners.json"), …)`, which did not know the override and returned the unsettled bytes of the snapshot: admitted registry and boundary registry differed, `requireBuildOwnerRegistryAuthorityV1` threw. A peer's live registry edit cannot cause it: a snapshot read never consults the live file, and a live read is pinned.

Fix:
- `BUILD/📥️inputs/🔏️revision/🟨️.mjs` (+ `.d.mts`): `settleAuthorityTextV1(key,text|undefined)` / `settledAuthorityTextV1(key)`; `pinnedAuthorityReadV1` answers a settled key first. Every authority read of the registry (reader, discovery, prefetch, config) therefore judges source authority against the settled registry of its own snapshot, whatever pin it runs in. `settleBuildOwnerRegistrySourceV1` (owner-discovery) now settles that key.
- Additive live edits do not invalidate a running build: a snapshot read never reads the live registry, a live read reads it once per pin; the live publication of the settle is only for the next reads.
- Genuine change at the boundary is typed and bilingual: `ownerRegistryChangedV1()` (`🔐️authority/🟦️.ts`, text `OwnerRegistryChanged` in `🧬️schema/🔣️.json`) with code `BUILD_OWNER_REGISTRY_CHANGED` and message `EN | DE` (the English text keeps the old wording); the resident service classifies it (`registryChangedOfV1` in `🏡️resident/🏛️service/🧯️failure/🟨️.mjs`, key `host-graph-registry-changed`, en/de in the resident schema, code `stale`, retry later) instead of `internal`/"unexpected failure".
- Tests (`🧭️registry-follow/🧪️tests/🟦️.ts`, 15 pass): every fixture case now also asserts that the pinned boundary read equals the admitted registry and that `requireBuildOwnerRegistrySourceV1` accepts it; a new test covers the typed refusal, its two languages and the resident classification.
