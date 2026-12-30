from csv import DictReader
from pathlib import Path
p=Path("✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🧫️fixtures/rule-keep.csv")
with p.open() as f:
 for row in DictReader(f):
  assert ("TOP" if row["direction"]=="keep" else row["direction"])==row["expected_direction"]
  assert ({"keep":"false","allow":"true","forbid":"false"}[row["allowed"]])==row["expected_allowed"]
print("three rule cases match the independent CSV oracle")
