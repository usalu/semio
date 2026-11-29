"""🔩 Compare borrowed steel scalar projections with their typed records and SQL columns."""
from pathlib import Path
import json
import re
import sqlite3
import sys


artifacts = Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts")
subset = next(artifacts.glob("*en1993/*standards/*1/*subsets/*any"))
snapshot = next(subset.glob("*schema/*snapshot"))
sqlite = next(subset.glob("*io/*sqlite/*snapshot"))
typed = next(sqlite.glob("*.rs")).read_text()
borrowed = next(sqlite.glob("*admission/*.rs")).read_text()
database = sqlite3.connect(":memory:")
database.executescript(next(sqlite.glob("*.sql")).read_text())
records = {}
enums = {}
for file in snapshot.rglob("*.rs"):
    source = re.sub(r'//[^\n]*', '', file.read_text())
    for name, body in re.findall(r'pub struct (\w+)\s*\{([^{}]*)\}', source):
        records[name] = re.findall(r'pub (\w+)\s*:\s*([\w<>:]+)', body)
    for name, body in re.findall(r'pub enum (\w+)\s*\{([^{}]*)\}', source):
        enums[name] = [v.strip() for v in body.split(',') if v.strip()]

def role(record, field):
    fields = dict(records[record])
    index = list(fields).index(field)
    kind = fields[field]
    if kind in {"f64", "String", "bool"}:
        tag = {"f64":"Real", "String":"Text", "bool":"Boolean"}[kind]
        return f"{tag}({index})"
    if kind in {"u8", "u32"}:
        return f"Unsigned({index},{kind}::MAX as u64)"
    names = enums[kind]
    texts = dict(re.findall(kind + r'::(\w+)\s*=>\s*"([^"]+)"', typed))
    values = ",".join(json.dumps(texts[name]) for name in names)
    return f"Enumeration({index},&[{values}])"

root = dict(records["En1993Snapshot"])
actions = {}
loop = r'for\(n,v\)in self\.(\w+)\.iter\(\)\.enumerate\(\)\{(?:let id=)?p\.insert(?:_float)?\("(\w+)",&\[Cell::Integer\(1\),ordinal\(n\)\?,(.*?)\](?:,[A-Z_]+)?\)\?'
for field, table, cells in re.findall(loop, typed):
    record = root[field][4:-1]
    fields = re.findall(r'\bv\.(\w+)', cells)
    physical = list(database.execute('select name from pragma_table_info(?)', (table,)))
    authored = [row for row in physical[3:] if '_ieee754_' not in row[0]]
    assert len(fields) == len(authored), (table, fields, authored)
    roles = ','.join(role(record, name) for name in fields)
    pattern = r'(n::entity\(out,"'+table+r'",1,index,&n::cells\((?:n::record\(v\)\?|v),\[)(.*?)(\]\)\?,)'
    old = re.search(pattern, borrowed)
    assert old, table
    if old[2] != roles:
        actions[table] = [old[2], roles]
assert len(re.findall(loop,typed)) == len([name for name,kind in root.items() if kind.startswith("Vec<")])-1
if "--json" in sys.argv:
    print(json.dumps(actions))
else:
    for table in actions:
        print(table)
    sys.exit(bool(actions))
