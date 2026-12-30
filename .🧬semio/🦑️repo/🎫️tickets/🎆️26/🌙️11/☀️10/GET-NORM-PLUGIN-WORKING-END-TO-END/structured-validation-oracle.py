import json
import sqlite3
import subprocess
from pathlib import Path

base = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/👷️job/📨️emission/🏛️host/🧩️structured/🔎️validation/🧪️cases.json")
case = json.loads(base.read_text())
text = json.dumps(case["value"], ensure_ascii=False, separators=(",", ":"))
length = sqlite3.connect(":memory:").execute("select length(cast(? as blob))", (text,)).fetchone()[0]
assert length == case["firstPassingBytes"], (text, length)
binary = ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️10/GET-NORM-PLUGIN-WORKING-END-TO-END/🗑️generated/structured-validation-harness"
for line in subprocess.check_output([binary], text=True).splitlines():
    limit, accepted = line.split()
    assert (accepted == "true") == (int(limit) >= length), line
print("structured validation JSON and SQLite oracle passed")
