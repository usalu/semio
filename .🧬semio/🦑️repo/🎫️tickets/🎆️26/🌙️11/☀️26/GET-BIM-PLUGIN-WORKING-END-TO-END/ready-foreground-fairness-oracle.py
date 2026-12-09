import json
import pathlib
import sqlite3

rows=json.loads(pathlib.Path(__file__).with_name("ready-foreground-fairness.json").read_text())
db=sqlite3.connect(":memory:")
db.execute("create table cases(name text,installed integer,marker integer,readyAge integer,installStage integer,staleLauncher integer,inflight integer,memoryOk integer,waitAge integer,priority text,quiet integer,elastic integer,install integer,grow integer,upgrade integer,deferElapsed integer,expected text)")
db.executemany("insert into cases values(:name,:installed,:marker,:readyAge,:installStage,:staleLauncher,:inflight,:memoryOk,:waitAge,:priority,:quiet,:elastic,:install,:grow,:upgrade,:deferElapsed,:expected)",rows)
sql="""select name,expected,case when inflight then 'adopt' when not memoryOk then 'memory'
when installed and marker and readyAge between 0 and 604800000 and installStage and not staleLauncher
 and waitAge>=300000 and priority<>'lent' and not quiet and not elastic and not install and not grow and not upgrade and deferElapsed between 0 and 299999 then 'defer' else 'run' end from cases"""
for name,expected,actual in db.execute(sql):
    assert actual==expected,(name,expected,actual)
print(f"SQLite readiness fairness oracle: {len(rows)} cases passed")
