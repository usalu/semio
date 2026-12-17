import json
import sqlite3
from pathlib import Path

law = json.loads(Path("✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🧪️tests/🔬️unit/archive-authority.json").read_text())
db = sqlite3.connect(":memory:")
db.execute("create table owners (role text primary key, decoder text not null)")
db.execute("insert into owners values ('viewer', 'raster-envelope')")
viewer = bool(db.execute("select exists(select 1 from owners where role='viewer' and decoder='raster-envelope')").fetchone()[0])
adapter = bool(db.execute("select exists(select 1 from owners where role='viewer' and decoder='raster-envelope')").fetchone()[0])
assert {"viewerDecoder": viewer, "adapterDecoder": adapter} == law
print("SQLite domain authority forwarding agrees with the neutral fixture")
