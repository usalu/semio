"""🕰️ Independently check complete daily intervals with SQLite window functions."""
import json, math, re, sqlite3
from pathlib import Path
ROOT=Path(__file__).parent
fixture=json.loads((ROOT/'compact-complete-day.fixture.json').read_text())
def admissible(fields):
    groups=[]; period=False; profile=None; pending=None
    for raw in fields:
        text=str(raw).strip()
        if pending is not None:
            try: value=float(text)
            except ValueError: return False
            if not math.isfinite(value): return False
            profile.append(pending); pending=None
        elif re.match(r'^through\s*:',text,re.I):
            if period and profile is None: return False
            period=True; profile=None
        elif re.match(r'^for\s*:\s*\S',text,re.I):
            if not period: return False
            profile=[]; groups.append(profile)
        elif re.match(r'^interpolate\s*:',text,re.I):
            if profile is None or profile: return False
        else:
            m=re.fullmatch(r'until\s*:\s*(\d{1,2})\s*:\s*(\d{2})',text,re.I)
            if profile is None or not m: return False
            hour,minute=map(int,m.groups())
            if hour>24 or minute>59 or (hour==24 and minute): return False
            pending=hour*60+minute
    if not period or profile is None or pending is not None or not groups: return False
    db=sqlite3.connect(':memory:')
    db.execute('create table intervals(day integer, position integer, end integer)')
    for i,ends in enumerate(groups):
        if not ends: return False
        db.executemany('insert into intervals values (?,?,?)',((i,j,n) for j,n in enumerate(ends)))
    bad=db.execute('''select count(*) from (select end,lag(end,1,0) over (partition by day order by position) prev from intervals) where end<=prev''').fetchone()[0]
    unfinished=db.execute('select count(*) from (select day,max(end) last from intervals group by day having last!=1440)').fetchone()[0]
    return bad==0 and unfinished==0
for case in fixture['cases']:
    actual=admissible(case['fields'])
    assert actual==case['accepted'],(case['name'],actual)
print(f"PASS independent SQLite interval oracle: {len(fixture['cases'])} fixtures")
