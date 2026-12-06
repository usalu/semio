# Snapshot lock check refused scope members the capture never held

## Diagnosis (verified)
- The failing run used the lane `/Users/ueli/.l/3f08/s/repo` (receipt digest `8c38f3ebcdc3`). Its manifest held no `♻️mit-bestand` entry at all: the capture roots are `🧰️framework`, `.storybook`, `🏢️semio-tech`, `✏️s` plus the roots Cargo workspaces reach (`🌎️hub`, `🎓️teaching`). `♻️mit-bestand` is no Cargo root, so it was never captured.
- The lane held only stray leftovers there (root `package.json`, `bun.lock`, three `📋️project.json`), no member `package.json`.
- `requireJavascriptLocksInSyncV1(<snapshot root>)` (probe `snapshot-lock-probe.ts`) reproduced the refusal: 305 manifests read for the scope against 308 in the live tree. The lock check is correct; the snapshot it read was incomplete. Every scope is checked, even those the task never installs.

## Fix
`snapshotWorkspaceRootsV1` (`🏗️build/📸️snapshot/🟦️.ts`) now also adds the dependency scopes the lock check reads as source roots, through the new `snapshotDependencyScopeRootsV1`, which reuses `javascriptLockOwnerDirectoriesV1` and `readJavascriptLockManifestV1` of the lock check itself, so capture and check cannot drift apart. The effective limits, the journal filter, the native inventory request, the closure key (existing lanes re-verify once) and the persisted workspace roots all take it through the existing roots path. The lock check stays unchanged and strict. Cost: `♻️mit-bestand` (1948 files, 120 MB incl. media) is now part of every snapshot.

## Regression test
`🧭️closure/🧪️tests/🟦️.ts` plus fixture `🔣️.json` (`dependencyScopes`) and the independent Python oracle `🐍️.py`:
- scope roots and lock inputs equal the Python oracle and the fixture;
- the capture of a fixture checkout holds scope manifest, lock and member manifests, excludes `node_modules` and unrelated folders, and `requireJavascriptLocksInSyncV1` passes on the capture exactly as live;
- a real drift (member declares a dependency the lock lacks) is still refused from the snapshot, naming the member.

Run: `repo test-file -- <closure tests>` passes 6/6.

## Verification
- After the change, fresh lanes `repo` and `repo-2` hold the three member manifests; the probe reports 308 manifests for `♻️mit-bestand` and `IN SYNC` for every scope.
- Not re-run: the full `run-bim-native-prototype` launch (long); rerun it to confirm end to end.
- Unrelated pre-existing failure: `lock-sync/🧪️tests/🟦️.ts` test "every install path asks the lock check..." expects the string `buildOperationRequiresV1(command)==="dependencies"` but `🏃️task/🤝️shared/🟦️.ts` now reads `buildOperationRequiresV1(command,selected.tool)` (another agent's change).
