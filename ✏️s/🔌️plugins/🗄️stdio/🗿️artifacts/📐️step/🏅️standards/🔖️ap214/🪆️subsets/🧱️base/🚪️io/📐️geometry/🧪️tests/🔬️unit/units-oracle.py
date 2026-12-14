import sqlite3
import sys

text = sys.stdin.read()
unit = sys.argv[1]
db = sqlite3.connect(":memory:")
found, once = db.execute("SELECT instr(?, ?), (length(?) - length(replace(?, ?, \"\"))) / length(?)", (text, "SI_UNIT(" + unit + ",.METRE.)", text, text, "LENGTH_UNIT()", "LENGTH_UNIT()")).fetchone()
assert found > 0 and once == 1
print("ok")
