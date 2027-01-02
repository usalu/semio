import json
from pathlib import Path
import sqlite3

law = json.loads(Path("✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🗺️window-picture/🧪️authority/🔣️.json").read_text())["textTargets"]
db = sqlite3.connect(":memory:")
db.execute("""create table node (
    rank integer primary key, parent integer, id text, content text, x real, y real, size real,
    a real,b real,c real,d real,e real,f real, eligible integer
)""")
def add(rows, parent=None):
    for row in reversed(rows):
        rank = db.execute("insert into node values (null,?,?,?,?,?,?,?,?,?,?,?,?,?)", (
            parent,row["id"],row.get("content"),row.get("x"),row.get("y"),row.get("size"),
            *row.get("matrix",[1,0,0,1,0,0]),int(row.get("visible",True) and not row.get("locked",False))
        )).lastrowid
        add(row.get("children",[]),rank)
add(law["layers"])

targets = """
with recursive world(rank,a,b,c,d,e,f) as (
    select rank,a,b,c,d,e,f from node where parent is null and eligible
    union all
    select child.rank, p.a*child.a+p.c*child.b, p.b*child.a+p.d*child.b,
        p.a*child.c+p.c*child.d, p.b*child.c+p.d*child.d,
        p.a*child.e+p.c*child.f+p.e, p.b*child.e+p.d*child.f+p.f
    from node child join world p on child.parent=p.rank where child.eligible
), lines(rank,rest,widest,lines) as (
    select rank,content||char(10),0,0 from node where content is not null
    union all
    select rank,substr(rest,instr(rest,char(10))+1),
        max(widest,length(substr(rest,1,instr(rest,char(10))-1))),lines+1
    from lines where rest <> ''
), local(rank,x,y) as (
    select node.rank,node.x+horizontal.sign*max(lines.widest,1)*node.size*0.7,
        node.y+vertical.sign*node.size*1.2*case when vertical.sign>0 then lines.lines else 1 end
    from node join lines using(rank)
    cross join (select -1 as sign union all select 1) horizontal
    cross join (select -1 as sign union all select 1) vertical
    where lines.rest=''
), corners(rank,x,y) as (
    select local.rank,a*x+c*y+e,b*x+d*y+f from world join local using(rank)
)
select min(x),min(y),max(x),max(y) from corners group by rank order by rank
"""
def check(expected):
    actual = [[round(value,9) for value in row] for row in db.execute(targets).fetchall()]
    assert actual == expected, (actual,expected)

check(law["first"])
db.execute("update node set content=? where id=?", (law["changed"]["content"],law["changed"]["id"]))
check(law["after"])
print("SQLite confirms nested affine text boxes, hidden and locked exclusions, and trailing-line revision")
