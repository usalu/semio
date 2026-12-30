from pathlib import Path
import sqlite3

p=Path("🧰️framework/🔨️modules/🎒️pack/🔤️json/🧮️parser-and-grammar-cursor/🦀️.rs")
s=p.read_text()
demand=s.split("pub fn normal_step_demands",1)[1].split("pub fn step(",1)[0]
step=s.split("pub fn step_source",1)[1].split("fn bulk_run",1)[0]
assert "input.byte_at(self.position)" in demand
assert "json_character(input" in demand
assert "RetainedAllocationEffect" not in demand
assert "borrowed_read_source::character(input" in step
assert "self.bulk_run(input" in step

con=sqlite3.connect(":memory:")
con.execute("create table cases(name text, expected_run int, actual_run int, expected_generation int, actual_generation int, expected_base int, actual_base int, expected_pub int, actual_pub int, complete int, in_range int, quote int, budget int, expected text)")
cases=[
 ("paid",17,17,3,3,11,11,41,41,1,1,6,6,"read"),
 ("work short",17,17,3,3,11,11,41,41,1,1,6,5,"wait"),
 ("old generation",17,17,3,4,11,11,41,41,1,1,6,6,"refuse"),
 ("old base",17,17,3,3,11,12,41,41,1,1,6,6,"refuse"),
 ("other run",17,18,3,3,11,11,41,41,1,1,6,6,"refuse"),
 ("other publication",17,17,3,3,11,11,41,42,1,1,6,6,"refuse"),
 ("incomplete",17,17,3,3,11,11,41,41,0,1,6,6,"wait"),
 ("eof",17,17,3,3,11,11,41,41,1,0,6,6,"eof"),
]
con.executemany("insert into cases values (?,?,?,?,?,?,?,?,?,?,?,?,?,?)",cases)
query="""select name, expected, case when expected_run!=actual_run or expected_generation!=actual_generation or expected_base!=actual_base or expected_pub!=actual_pub then 'refuse' when not complete then 'wait' when not in_range then 'eof' when budget<quote then 'wait' else 'read' end from cases"""
for name,expected,actual in con.execute(query):
    assert expected==actual,(name,expected,actual)
print(f"PASS: {len(cases)} SQLite source binding/work/EOF model cases; production grammar has unmetered source reads in demand and step")
