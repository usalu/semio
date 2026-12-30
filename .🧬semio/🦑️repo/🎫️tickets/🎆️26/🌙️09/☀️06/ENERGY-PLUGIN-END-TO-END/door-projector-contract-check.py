from pathlib import Path
import sqlite3

root = Path("/Users/ueli/.l/3f08/c/e4eedb829d55/🧰️framework/🔨️modules/🌱️value")
listing = (root / "📋️list/🔗️persistent/🦀️.rs").read_text()
sealed = (root / "♻️retirement/🔗️arc-custody/🔒️sealed/🦀️.rs").read_text()
projection = (root / "🧬️retained-clone/🔗️projection/🦀️.rs").read_text()
assert "PERSISTENT_PAGE_FANOUT:usize=16" in listing
assert "usize::from(self.height)+1" in listing
assert "u64::from(self.height).checked_mul(PERSISTENT_PAGE_FANOUT as u64)" in listing
assert "self.source.as_ref().map(SharedOriginalStorage::alias)" in sealed
assert "if row.is_some()!=(index<len)" in listing
assert "including zero-sized fields" in projection
assert "self.accessor_work)?" in projection
con = sqlite3.connect(":memory:")
con.executescript("create table slots(rank integer primary key, source integer); insert into slots values (0, 7), (1, 7);")
assert con.execute("select count(distinct source), count(*) from slots").fetchone() == (1, 2)
for height in range(5):
    assert 16 * height + 6 >= 16 * height + 1
    assert height + 1 >= 1
print("Captured source anchors and SQLite alias countermodel checked; this is not a native execution or a proof of unsafe preconditions.")
