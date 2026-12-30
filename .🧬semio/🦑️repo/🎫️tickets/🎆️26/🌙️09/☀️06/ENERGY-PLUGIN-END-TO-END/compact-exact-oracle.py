"""🕰️ Derive exact hourly results using an independent SQLite interval join."""
import json, math, re, sqlite3
from pathlib import Path
cases=json.loads((Path(__file__).parent/"compact-exact.fixture.json").read_text())["cases"]

def oracle(fields):
    if len(fields)<4 or not isinstance(fields[0],str) or not re.fullmatch(r"through\s*:?[ \t]*12/31",fields[0].strip(),re.I): return None
    if not isinstance(fields[1],str) or not re.fullmatch(r"for\s*:?[ \t]*alldays",fields[1].strip(),re.I): return None
    rest=fields[2:]
    if rest and isinstance(rest[0],str) and re.fullmatch(r"interpolate\s*:?[ \t]*no",rest[0].strip(),re.I): rest=rest[1:]
    if not rest or len(rest)%2: return None
    pairs=[]
    for directive,value in zip(rest[::2],rest[1::2]):
        if not isinstance(directive,str): return None
        match=re.fullmatch(r"until\s*:?[ \t]*(\d{1,2})\s*:\s*(\d{1,2})",directive.strip(),re.I)
        if not match or int(match[2])!=0: return None
        hour=int(match[1])
        try: number=float(value)
        except (ValueError,TypeError): return None
        if not math.isfinite(number) or not 1<=hour<=24: return None
        pairs.append((hour,number))
    if pairs[-1][0]!=24: return None
    with sqlite3.connect(":memory:") as db:
        db.execute("create table ending(pos integer, hour integer, value real)")
        db.executemany("insert into ending values(?,?,?)",((i,h,v) for i,(h,v) in enumerate(pairs)))
        bad=db.execute("select count(*) from (select hour,lag(hour,1,0) over (order by pos) prev from ending) where hour<=prev").fetchone()[0]
        if bad: return None
        return [v for _,v in db.execute("with recursive hours(h) as (select 1 union all select h+1 from hours where h<24) select h,(select value from ending where hour>=h order by hour limit 1) from hours order by h")]
for row in cases:
    found=oracle(row["fields"])
    assert found==row["hourly"],(row["name"],found,row["hourly"])
print(f"PASS independent SQLite hourly profiles: {len(cases)} cases")
