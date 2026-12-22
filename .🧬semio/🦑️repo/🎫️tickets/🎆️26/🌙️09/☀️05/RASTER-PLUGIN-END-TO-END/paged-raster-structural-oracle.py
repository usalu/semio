import json, sqlite3, copy, sys
f=json.load(open(sys.argv[1], encoding="utf-8"))
def valid(d):
 c=sqlite3.connect(":memory:")
 c.executescript("create table l(i integer primary key,p integer,o integer,k text);create table a(i integer primary key,k text);create table v(i integer primary key,k text);create table e(p integer,o integer,v integer,k text);create table r(v integer);create table par(owner integer,ord integer,k text);")
 c.executemany("insert into l values(?,?,?,?)",[(i+1,x["parent"],x["ordinal"],x["kind"]) for i,x in enumerate(d["layers"])])
 c.executemany("insert into a values(?,?)",[(i+1,x["key"]) for i,x in enumerate(d["assets"])])
 c.executemany("insert into v values(?,?)",[(i+1,x["kind"]) for i,x in enumerate(d["values"])])
 c.executemany("insert into e values(?,?,?,?)",[(x["array"],x["ordinal"],x["value"],"array") for x in d["items"]]+[(x["object"],x["ordinal"],x["value"],"object") for x in d["members"]])
 c.executemany("insert into r values(?)",[(p["root"],) for x in d["layers"] for p in x.get("parameters",[])])
 c.executemany("insert into par values(?,?,?)",[(i,j,p["key"]) for i,x in enumerate(d["layers"]) for j,p in enumerate(x.get("parameters",[]))])
 checks=[
 "select 1 from (select k,lag(k) over(partition by owner order by ord) p from par) where p is not null and p>=k collate binary",
 "select 1 from l x left join l p on p.i=x.p where x.p is not null and (p.i is null or p.i>=x.i or p.k!='group')",
 "select 1 from (select o,row_number() over(partition by p order by i)-1 n from l) where o!=n",
 "select 1 from (select k,lag(k) over(order by i) p from a) where p is not null and p>=k collate binary",
 "select 1 from e left join v p on p.i=e.p left join v t on t.i=e.v where p.i is null or t.i is null or p.k!=e.k or e.v<=e.p",
 "select 1 from (select o,row_number() over(partition by p,k order by rowid)-1 n from e) where o!=n",
 "select 1 from (select v,count(*) n from (select v from e union all select v from r) group by v) where n!=1",
 "select 1 from v left join (select v from e union all select v from r) own on own.v=v.i where own.v is null"
 ]
 return not any(c.execute(q).fetchone() for q in checks)
for row in f["cases"]:
 d=copy.deepcopy(f["base"])
 for group,index,key,value in row["changes"]:d[group][index][key]=value
 actual=valid(d)
 print(row["id"],actual)
 assert actual==row["valid"],row["id"]
