"""🧮 Check the neutral frame transitions against SQL matching of the previous cursor rules."""
import json
from pathlib import Path
import sqlite3

fixture = json.loads(Path(__file__).with_name("pack-json-frame-actions.json").read_text())
db = sqlite3.connect(":memory:")
statement = """
select case
  when :object and :state in (0, 2) then
    case when :byte=125 and :state=0 then 'Close' when :byte=34 then 'Key' else 'Error' end
  when :object and :state=3 then case when :byte=58 then 'Colon' else 'Error' end
  when :object and :state=5 then
    case :byte when 125 then 'Close' when 44 then 'Comma' else 'Error' end
  when not :object and :state=0 and :byte=93 then 'Close'
  when not :object and :state=1 then
    case :byte when 93 then 'Close' when 44 then 'Comma' else 'Error' end
  else 'Value'
end
"""
for row in fixture["states"]:
    for byte in range(256):
        actual = db.execute(statement, {**row, "byte":byte}).fetchone()[0]
        assert actual == row["bytes"].get(str(byte), row["otherwise"]), (row, byte, actual)
print("2048 frame transitions match the independent SQLite grammar")
