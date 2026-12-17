"""🧪 Exercise canonical mounted generation and actor lease numbers."""
import json
from pathlib import Path
import sqlite3
import sys

ticket=Path(__file__).parent
prior=ticket/"make-draw-range-mounted-args-test.py"
exec(compile(prior.read_text(),str(prior),"exec"))
stage=Path(".cache/drwg")
manifest=json.loads((stage/"stage.json").read_bytes())["bases"]
name,=manifest
before=(Path(".cache/drwa/tree")/name).read_text().split("\n",1)[1]
replacement=(stage/"tree"/name).read_text().split("\n",1)[1]
out=Path(sys.argv[1])
body=out.read_text()
assert body.count(before)==1
body=body.replace(before,replacement)
for action in ("commitLayersRange","retireLayersRange"):
    fixture=valid[action]
    internal=dict(fixture,request=dict(fixture["request"],candidate="18446744073709551615"))
    if fixture!=internal:
        old=f"transfer({text(action)},{dsl(fixture)});"
        new=f"transfer({text(action)},{dsl(internal)});"
        assert body.count(old)==1
        body=body.replace(old,new)
cases=[]
for token,accepted in [("0",True),("18446744073709551615",True),("01",False),("x",False),("18446744073709551616",False)]:
    fixture=valid["prepareLayersRange"]
    scope=dict(fixture["request"]["scope"],activation=token)
    value=dict(fixture,request=dict(fixture["request"],scope=scope))
    cases.append((f"activation_{len(cases)}","prepareLayersRange",value,accepted))
for token,accepted in [("1",True),("18446744073709551615",True),("01",False),("0",False),("18446744073709551616",False)]:
    fixture=valid["commitLayersRange"]
    value=dict(fixture,request=dict(fixture["request"],candidate=token))
    cases.append((f"lease_{len(cases)}","commitLayersRange",value,accepted))
for label,action,value,accepted in cases:
    body+=f"""
#[test]
fn {label}(){{
    let payload={dsl(value)};
    assert_eq!(range_command::decode_mounted_draw_range({text(action)},&payload).is_ok(),{str(accepted).lower()});
}}
"""
out.write_text(body)
db=sqlite3.connect(":memory:")
for _,action,value,expected in cases:
    token=value["request"]["scope"]["activation"] if action=="prepareLayersRange" else value["request"]["candidate"]
    allowed=db.execute("""
        select length(?1) between 1 and 20 and ?1 not glob '*[^0-9]*'
          and (length(?1)=1 or substr(?1,1,1) != '0')
          and (length(?1)<20 or ?1 <= '18446744073709551615')
          and (?2 = 'prepareLayersRange' or ?1 != '0')
    """,(token,action)).fetchone()[0]
    assert bool(allowed)==expected
print(len(cases),"independent SQLite generation and lease cases")
