import json
import re
import sqlite3
import sys
from pathlib import Path

vocab, fixture = (Path(arg).read_text() for arg in sys.argv[1:])
db = sqlite3.connect(":memory:")
query = '''
SELECT coalesce(
  max(CASE WHEN lang.key = :locale THEN lang.value END),
  group_concat(lang.value, ' | ' ORDER BY lang.id)
)
FROM json_each(:vocab, '$.codes') AS reason
JOIN json_each(:vocab, '$.labels') AS label ON label.key = reason.value
JOIN json_each(label.value) AS lang
WHERE reason.key = :message
'''
for row in json.loads(fixture)["cases"]:
    primary = re.split("[-_]", row["locale"])[0].lower()
    result, = db.execute(query, {"vocab": vocab, "locale": primary, "message": row["message"]}).fetchone()
    assert result == row["expected"], row
print("SQLite verified all service refusal cases")
