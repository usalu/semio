"""🧪 Independently check the neutral release balance with SQLite."""
import json, sqlite3
from pathlib import Path
root = Path(__file__).resolve().parents[7]
fixture = json.loads((root / "✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📤️step-balance/🧪️tests/🔣️.json").read_text())
live = fixture['seed']['frame'] + fixture['seed']['queue']
remaining = fixture['seed']['limit']
db = sqlite3.connect(':memory:')
for turn in fixture['turns']:
    live, remaining, headroom = db.execute('select ? + ? - ?, ? - ?, (? - ?) - (? + ? - ?)', (live, turn['allocate'], turn['release'], remaining, turn['release'], remaining, turn['release'], live, turn['allocate'], turn['release'])).fetchone()
    assert (live, remaining, headroom) == (turn['live'], turn['remaining'], turn['headroom'])
assert len(fixture['cases']) == 7
print('balance', live, remaining, headroom)
