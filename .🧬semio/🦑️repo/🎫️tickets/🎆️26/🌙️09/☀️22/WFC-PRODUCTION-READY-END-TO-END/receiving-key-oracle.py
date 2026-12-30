from pathlib import Path
import sqlite3,json
root=Path(__file__).resolve().parents[7]
p=root/"🧰️framework/🔨️modules/🗣️dsl/🧬️schema/🛫️encode/🛬️receiving/🧪️tests/🔣️.json"
fixture=json.loads(p.read_text());db=sqlite3.connect(":memory:")
slots=["primary","quoteRefusal","allocationRefusal","allocationFailure","receiptRefusal","receiptCompletion","retainedProgress"]
for row in fixture["cases"]:
 sql="""with slots as (select cast(key as integer) pos,value from json_each(?1)), enabled as (select pos,value from slots where value='retainedProgress' or exists(select 1 from json_each(?2) where value=slots.value)) select pos,value from enabled order by pos limit 1 offset ?3"""
 found=db.execute(sql,(json.dumps(slots),json.dumps(row["present"]),row["rank"])).fetchone()
 assert (found[1] if found else None)==row["key"],row
 assert 3+(found[0]+1 if found else len(slots))==row["visits"],row
print(f"{len(fixture['cases'])} funded rank cases agree with SQLite")
