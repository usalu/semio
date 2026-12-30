"""🔎 Independent SQLite admission and identity law for the normalized export slice."""
import json,math,sqlite3
from pathlib import Path
D=Path(__file__).parent
fixture=json.loads((D/'central-air-export-inverse.fixture.json').read_text())
def admit(m):
 numeric=('flow_m3_s','fan_pressure_pa','fan_efficiency','heating_capacity_w','heating_efficiency','minimum_c','maximum_c','setpoint_c')
 if not all(isinstance(m[k],(int,float)) and not isinstance(m[k],bool) and math.isfinite(m[k]) for k in numeric):return False
 if not all(isinstance(row['value'],(int,float)) and not isinstance(row['value'],bool) and math.isfinite(row['value']) for row in m['schedules']):return False
 if not m['loop_name'].isascii() or not m['zone_name'].isascii():return False
 db=sqlite3.connect(':memory:')
 db.executescript('''create table schedules(id integer primary key,value real not null);create table candidate(loop_id integer,design_id integer,manager_id integer,zone_id integer,supply_node_id integer,return_node_id integer,loop_name text,manager_name text,zone_name text,availability_id integer,setpoint_id integer,flow_m3_s real,fan_pressure_pa real,fan_efficiency real,heating_capacity_w real,heating_efficiency real,minimum_c real,maximum_c real,setpoint_c real,cooling integer,reheat integer,outdoor integer,thermostat integer);''')
 try:
  db.executemany('insert into schedules values (:id,:value)',m['schedules'])
  row={k:v for k,v in m.items() if k!='schedules'}
  db.execute('insert into candidate values ('+','.join(':'+k for k in row)+')',row)
  ok=db.execute('''select count(*) from candidate c join schedules a on a.id=c.availability_id join schedules s on s.id=c.setpoint_id where
    c.loop_id=6000 and c.design_id=6001 and c.manager_id=6002 and c.zone_id=1 and c.supply_node_id=1 and c.return_node_id=2
    and substr(c.loop_name,-5)=' Loop' and length(trim(substr(c.loop_name,1,length(c.loop_name)-5)))>0
    and c.manager_name=c.loop_name||' supply setpoint' and length(trim(c.zone_name))>0
    and c.availability_id!=c.setpoint_id and a.value=1 and s.value=c.setpoint_c
    and exists(select 1 from schedules y where y.id!=c.availability_id and y.id!=c.setpoint_id and y.value=1)
    and c.flow_m3_s>0 and c.fan_pressure_pa>=0 and c.fan_efficiency>0 and c.fan_efficiency<=1
    and c.heating_capacity_w>0 and c.heating_efficiency>0 and c.heating_efficiency<=1
    and c.minimum_c<=c.setpoint_c and c.setpoint_c<=c.maximum_c
    and not c.cooling and not c.reheat and not c.outdoor and not c.thermostat''').fetchone()[0]==1
 except (sqlite3.IntegrityError,sqlite3.OperationalError):ok=False
 finally:db.close()
 return ok
def main():
 for case in fixture['cases']:
  value={**fixture['model'],**case['change']};assert admit(value)==case['accepted'],case['name']
 print(f"PASS {len(fixture['cases'])} independent SQLite export admission cases")
if __name__=='__main__': main()
