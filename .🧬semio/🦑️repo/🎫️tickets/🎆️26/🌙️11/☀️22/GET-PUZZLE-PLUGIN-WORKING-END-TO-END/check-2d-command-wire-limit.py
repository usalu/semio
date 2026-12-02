"""📏️ Verify the 2D production bridge selects the Puzzle import bound against SQLite."""
import json
from pathlib import Path
import sqlite3

ticket = Path(__file__).resolve().parent
root = Path.cwd()
law = json.loads((ticket / "2d-command-wire-limit.json").read_text())
editor = root / "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧠️artifact-editor/🦀️.rs"
retained = root / "✏️s/🔌️plugins/🧩️puzzle/🎮️commands/🧵️retained/🦀️.rs"
policy = editor.parent.parent / "🔧️play-app-retained-commands-and-tool-proofs/🦀️.rs"
producer = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🎮️command/🧬️op-binary/🦀️.rs"
source = editor.read_text()
assert "fn original_action_command_producer()" in source
assert 'command.action_id() == "importSnapshot" { PUZZLE2D_COMMAND_RAW_BYTES } else { semio_plugin::RUNTIME_COMMAND_WIRE_MAXIMUM }' in source
assert "PUZZLE2D_COMMAND_RAW_BYTES: usize = crate::retained_command::PUZZLE_IMPORT_RAW_BYTES" in policy.read_text()
assert f'RUNTIME_COMMAND_WIRE_MAXIMUM:usize={law["ordinaryWireBytes"]:_}' in producer.read_text()
retained_source = retained.read_text()
assert "PUZZLE_IMPORT_TOTAL_BYTES: usize = PUZZLE_COMMAND_OUTPUT_BYTES" in retained_source
assert "PUZZLE_IMPORT_RAW_BYTES: usize = 2 * PUZZLE_IMPORT_TOTAL_BYTES + PUZZLE_COMMAND_RAW_BYTES" in retained_source
assert f'PUZZLE_COMMAND_OUTPUT_BYTES: usize = {law["fileBytes"]:_}' in retained_source
assert f'PUZZLE_COMMAND_RAW_BYTES: usize = {law["envelopeBytes"]:_}' in retained_source
with sqlite3.connect(":memory:") as database:
    for row in law["cases"]:
        (admitted,) = database.execute("SELECT ? <= CASE WHEN ? = ? THEN 2 * ? + ? ELSE ? END", (row["wireBytes"],row["action"],law["importAction"],law["fileBytes"],law["envelopeBytes"],law["ordinaryWireBytes"])).fetchone()
        assert bool(admitted) == row["admitted"]
print(f'Puzzle 2D command wire selection: {len(law["cases"])} SQLite cases passed')
