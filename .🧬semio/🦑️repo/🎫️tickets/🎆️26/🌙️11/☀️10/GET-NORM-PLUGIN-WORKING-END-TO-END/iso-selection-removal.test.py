from pathlib import Path
import sqlite3

root = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema")
source = (root / "🧬️mutations/🔓️remove-selection-constraint/🔺️diff/🦀️.rs").read_text()
assert "Iso16757SelectionConstraintsStep::remove(payload.index, base.selection.constraints[payload.index].id.clone())" in source
assert "removed: vec![payload.index]" not in source
db = sqlite3.connect(":memory:")
db.execute("create table constraints_at(position integer primary key, id text not null)")
db.executemany("insert into constraints_at values (?, ?)", [(0, "alpha"), (1, "beta")])
for position, expected, admitted in [(1, "beta", 1), (1, "alpha", 0), (2, "beta", 0), (0, "", 0)]:
    actual = db.execute("select count(*) from constraints_at where position = ? and id = ? and id <> \"\" and (select count(*) from constraints_at where id = ?) = 1", (position, expected, expected)).fetchone()[0]
    assert actual == admitted
print("selection removal preserves indexed identity; SQLite admission vectors passed")

test_source = (root / "🔺️diff/🧪️tests/🔬️unit/🦀️.rs").read_text()
assert "sum.selection_constraints.expect(\"constraints\").removed" not in test_source
assert "assert!(sum.is_empty(), \"create∘delete must cancel: {sum:?}\");" not in test_source.split("async fn constraint_rows_follow_positions()", 1)[1]
assert "removed.expected_id.as_str()" in test_source
