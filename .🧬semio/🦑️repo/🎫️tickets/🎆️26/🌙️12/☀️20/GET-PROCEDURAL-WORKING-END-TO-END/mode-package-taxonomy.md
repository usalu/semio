# Mode Package Taxonomy

Block’s `✏️s/🔌️plugins/🧱️block/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes` holds `✏️edit` and the collection’s own `📦️packages/🦀️rust`. The taxonomy declares `packagesDirName`; both catalog validation and policy completeness incorrectly classified that owner as a mode. Both now exclude only that declared directory from mode iteration.

The language-neutral fixture and SQLite oracle exercise both real validators, proving all five missing facets still fail on a true incomplete mode. Red run `20261221T042358223Z-95243-cpmymt`; green `20261221T042411048Z-95499-n72b26`. No Cargo build ran.

The permanent regression now uses `SEMIO_TEST_ARTIFACT_DIR` instead of embedding a ticket path. With this ticket’s generated directory supplied, it passed in `20261221T042656040Z-99677-oxsprs`.
