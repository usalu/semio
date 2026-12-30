"""🔎 Independent SQLite admission law for the detached one-zone normalized candidate."""
import json,sqlite3
from pathlib import Path
D=Path(__file__).parent
fixture=json.loads((D/'central-air-native-admission.fixture.json').read_text())
def admit(c):
 db=sqlite3.connect(':memory:');db.execute('pragma foreign_keys=on')
 db.executescript('''create table zone(id integer primary key,multiplier integer not null check(multiplier=1));
 create table schedule(id integer primary key,value real not null);
 insert into zone values(1,1);insert into schedule values(11,1),(12,32),(13,1);
 create table candidate(loop_id integer check(loop_id=6000),design_id integer check(design_id=6001),manager_id integer check(manager_id=6002),zone_id integer references zone(id),supply_node_id integer check(supply_node_id=1),return_node_id integer check(return_node_id=2),availability_id integer references schedule(id),setpoint_id integer references schedule(id),always_id integer references schedule(id),flow_m3_s real check(flow_m3_s>0),fan_pressure_pa real check(fan_pressure_pa>=0),fan_efficiency real check(fan_efficiency>0 and fan_efficiency<=1),heating_capacity_w real check(heating_capacity_w>0),heating_efficiency real check(heating_efficiency>0 and heating_efficiency<=1),minimum_c real,maximum_c real,setpoint_c real,check(minimum_c<=setpoint_c and setpoint_c<=maximum_c),check(availability_id!=setpoint_id and availability_id!=always_id and setpoint_id!=always_id));''')
 try:
  keys=list(c); db.execute('insert into candidate values ('+','.join(':'+k for k in keys)+')',c)
  ok=db.execute('''select count(*) from candidate c join schedule a on a.id=c.availability_id join schedule s on s.id=c.setpoint_id join schedule y on y.id=c.always_id where a.value=1 and y.value=1 and s.value=c.setpoint_c''').fetchone()[0]==1
 except (sqlite3.IntegrityError,sqlite3.OperationalError): ok=False
 finally: db.close()
 return ok
def main():
 for case in fixture['cases']:
  c={**fixture['candidate'],**case['change']};assert admit(c)==case['accepted'],case['name']
 print(f"PASS {len(fixture['cases'])} deterministic identity, FK and numeric admission cases")
if __name__=='__main__': main()
