import json, sqlite3
from pathlib import Path
rows=json.loads(Path(".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/png-import-native-phases.fixture.json").read_text())
c=sqlite3.connect(':memory:')
for row in rows:
 phase=c.execute("select case when ? then 'publication' when ? then 'candidate' when ? or ? then 'png' when ? then 'base64' else 'receiving' end", (row['decoded'],row['pngReady'],row['pngStarted'],row['bytes'],row['started'])).fetchone()[0]
 assert phase==row['phase'],row['name']
print('SQLite checked',len(rows),'phase vectors')
