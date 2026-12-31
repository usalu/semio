# Native-preview font diagnostic audit

The font entries in `os-types-native-preview-post-focus-current.log` are all in tests. `git status --short` for `♾️infinite/🔤️fonts` was clean at inspection: these are tracked files, not the staged-deletion plus untracked restored-copy pattern used to identify the earlier folder capture pair.

The production font paths are active build and activation infrastructure. `👓️reading/🟦️.ts` exports `withInfiniteFontArtifactV1`, requiring issued invocation/control, matching actual build mode, a repository artifact lease and its task lifetime. It is called by OS activation preparation, execution and serving, and by the repo playground. `📸️prepared/🟦️.ts` publishes the prepared font artifact from a retained source cut and is called by the prepared playground. These errors alone do not show a runtime font or chrome failure; a healthy production font artifact still matters for the actual launch path.

The first red test `👓️reading/🧪️tests/🟦️.test.ts` imports the absent old `requireInfiniteFontPublishedV1` and expects `fixture.publication`, while its current JSON fixture has only request validation `cases` for prototype, release, invalid mode and an extra path. Running the test fails before any case with a missing-export `SyntaxError`. Its replacement should exercise the current issued-capability and artifact ownership contract with the present fixture; reviving the absent helper as a compatibility API would test the wrong path.

`📸️prepared/🧪️tests/binding.test.ts` reports two type errors because the observed repository artifact members in its fixture no longer satisfy `RepositoryArtifactGroupMemberV1`. `📸️prepared/🧪️tests/🟦️.test.ts` intentionally supplies a forged unbranded claim and has a static claim-brand error. `📸️prepared/🧪️tests/held.test.ts` reports implicit-any callback parameters around dynamically imported preparation ports; the snapshot alone does not establish whether those imports also fail at runtime. The binding and forged-claim tests executed successfully together: three passed, 11 assertions. Their green runtime result does not resolve their static contract errors.

Smallest verified red and green commands, from the workspace root:

```sh
repo tools exec --light bun -- test './🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🔤️fonts/👓️reading/🧪️tests/🟦️.test.ts'
repo tools exec --light bun -- test './🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🔤️fonts/📸️prepared/🧪️tests/binding.test.ts' './🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🔤️fonts/📸️prepared/🧪️tests/🟦️.test.ts'
```

`repo test-file --dry-run` classifies the reading and binding files as plain tests with no automatic typecheck. The font subtree also has `lineage`, `reuse`, `ordering`, `held`, and preparation tests; a focused `repo typecheck` on the repaired files is needed in addition to the Bun runtime suite. The separate font-test worker has been notified. No production source was edited in this audit.
