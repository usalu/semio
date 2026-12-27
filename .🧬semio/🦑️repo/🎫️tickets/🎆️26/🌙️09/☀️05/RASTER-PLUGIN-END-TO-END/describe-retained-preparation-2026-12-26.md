# Retained describe preparation

Explicit `--snapshot-root` describes no longer invoke preparation against the live checkout; the driver still performs its existing managed-root validation, hold and digest proof before building. Live and fresh-capture describes keep owner preparation. The stage contract permits omission of the preparation port, preserving support-before-build ordering.

Regression `🧪️tests/describe-source.test.ts` exercises the extracted actual entry with JSON cases and an independent SQLite policy oracle. Before the fix it failed for the retained snapshot (run `20261226T202816290Z-91153-2ews54`); after the fix it passed (run `20261226T202852373Z-92083-zvoshf`, 30 assertions). The relevant existing support/snapshot checks passed (run `20261226T202852373Z-92084-nvadip`).

The full existing stage suite initially had five failures unrelated to the change; the original describe line was substituted in memory using a temporary Bun preload without modifying the tree, and the same five failures remained (run `20261226T203029990Z-96919-bxnej0`). Four stale retained-snapshot assertions/mocks were updated. The combined suite then had 18 passes and one pre-existing failure (run `20261226T203125599Z-881-mgds5s`): the old component-capture registry test extracts a changed capture function without its `holdOwnedRunSourceV1` dependency. Its broader harness was left untouched. The temporary preload was removed.

The operator reports the subsequent patched release retry reached fresh descriptor and exact scheduler receipt hit; a later independent registry/headroom wait is under separate investigation. No compiler build was run by this work.
