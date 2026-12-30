"""🔎 Independent SQLite oracle for committed exact-record notice ownership."""
import sqlite3
DB=sqlite3.connect(':memory:')
DB.executescript('''create table owner(kind text,name text,primary key(kind,name));
create table connection(kind text,reference_name text,owner_name text);
create table notice(seq integer primary key,code text,kind text,name text);
insert into owner values('Fan:ConstantVolume','Central Fan'),('ZoneHVAC:AirDistributionUnit','Central ADU');
insert into connection values('ZoneHVAC:AirDistributionUnit','cENTRAL aDU','Central ADU');
insert into notice values
(1,'epjson.object.unknown-type','Fan:ConstantVolume','Central Fan'),
(2,'epjson.object.unknown-type','Fan:ConstantVolume','Other Fan'),
(3,'epjson.zone-equipment.unsupported-type','ZoneHVAC:AirDistributionUnit','cENTRAL aDU'),
(4,'epjson.zone-equipment.unsupported-type','Fan:ConstantVolume','Central Fan'),
(5,'epjson.unrelated','Fan:ConstantVolume','Central Fan'),
(6,'epjson.object.unknown-type','Fan:ConstantVolume','CENTRAL FAN'),
(7,'epjson.zone-equipment.unsupported-type','ZoneHVAC:AirDistributionUnit','Central ADU');''')
QUERY='''select seq from notice n where not (? and (
 (n.code='epjson.object.unknown-type' and exists(select 1 from owner o where o.kind=n.kind and o.name=n.name)) or
 (n.code='epjson.zone-equipment.unsupported-type' and n.kind='ZoneHVAC:AirDistributionUnit' and exists(select 1 from connection c join owner o on o.kind=c.kind and o.name=c.owner_name where c.kind=n.kind and c.reference_name=n.name))
 )) order by seq'''
assert [r[0] for r in DB.execute(QUERY,(1,))]==[2,4,5,6,7]
assert [r[0] for r in DB.execute(QUERY,(0,))]==[1,2,3,4,5,6,7]
DB.close();print('PASS independent SQLite exact owner and admitted-reference notice law')
