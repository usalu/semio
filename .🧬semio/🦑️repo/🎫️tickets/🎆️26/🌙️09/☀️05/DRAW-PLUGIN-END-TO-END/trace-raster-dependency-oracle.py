"""🧪 Compare the staged Rust dependency flags with relational closure."""
from pathlib import Path
import sqlite3
import sys

nodes, edges = Path(sys.argv[1]).read_text().split("--\n")
db = sqlite3.connect(":memory:")
db.executescript("""
create table node(i int primary key, kind text, parent int, subtree_end int, visible int, asset text);
create table operand(source int, target int);
""")
for i, line in enumerate(nodes.splitlines()):
    k, p, end, visible, asset = line.split()
    db.execute("insert into node values(?,?,?,?,?,?)", (i, k, None if p=="-" else int(p), int(end), int(visible), asset))
db.executemany("insert into operand values(?,?)", (tuple(map(int, row.split())) for row in edges.splitlines()))
wanted = db.execute("""
with recursive needed(i) as (
  select target from operand
  union
  select child.i from node child join node parent on child.parent=parent.i join needed n on n.i=parent.i where parent.kind='G'
)
select node.i, subtree_end, (node.kind='T' and needed.i is not null),
  case when (node.kind='T' and (node.visible or needed.i is not null))
   or (node.kind='I' and node.visible) then node.asset else '-' end
from node left join needed on node.i=needed.i order by node.i
""").fetchall()
actual = [(int(i),int(end),int(kept),asset) for i,end,kept,asset in map(str.split,sys.stdin)]
assert actual == wanted, (actual,wanted)
print(f"{len(wanted)} authored positions match SQLite reachability, scope retention and raster selection")
