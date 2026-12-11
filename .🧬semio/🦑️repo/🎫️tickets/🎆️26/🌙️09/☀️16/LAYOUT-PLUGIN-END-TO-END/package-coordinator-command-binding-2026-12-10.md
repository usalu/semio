# Package Coordinator Command Binding — 2026-12-10

The shared PackageAssetCoordinator Store-authority turn now rejects a supplied command operation id that differs from the admitted coordinator operation. Previously the same valid Store publication and revision could produce a turn for a different command context; operation checks in later work did not prevent that incorrect admission. This guard does not establish actor/session authority or custody and the retained command continues to reject present originals. The coordinator remains unmounted in production.

The language-neutral asset-source.json includes admitted and substituted command cases; the actual Store fixture consumes both. A separate Lodash oracle evaluated the operation equality cases as [true,false], matching the fixture. The Rust regression was not executed: repo test-file --remote-only reported no eligible compatible worker. No Rust build or passing Rust test is claimed.

Changed files: asset-source coordinator implementation, retained asset-source-test.rs, and retained asset-source.json.
