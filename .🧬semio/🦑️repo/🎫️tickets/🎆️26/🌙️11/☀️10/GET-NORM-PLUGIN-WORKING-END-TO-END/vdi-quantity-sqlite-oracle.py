from pathlib import Path
import re, sqlite3
r=Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🏭️vdi3805")
enum=next(r.rglob("🔤️localized-text-and-units/🦀️.rs")).read_text().split("pub enum VdiQuantityKind {",1)[1].split("}\n",1)[0]
variants=re.findall(r"^    ([A-Z][A-Za-z]+),$",enum,re.M)
source=next(r.rglob("🚪️io/🪶️sqlite/📸️snapshot/🦀️.rs")).read_text()
w=dict(re.findall(r"VdiQuantityKind::(\w+)=>\"(\w+)\"",source.split("fn read_quantity",1)[0]))
reader=dict(re.findall(r"\"(\w+)\"=>Ok\(VdiQuantityKind::(\w+)\)",source.split("fn read_quantity",1)[1].split("fn edition",1)[0]))
assert set(w)==set(variants),(set(variants)-set(w),set(w)-set(variants))
assert len(set(w.values()))==len(w) and {v:k for k,v in w.items()}==reader
db=sqlite3.connect(":memory:");db.execute("create table q (name text primary key, value text not null unique)");db.executemany("insert into q values (?,?)",w.items())
for name,value in db.execute("select name,value from q"): assert reader[value]==name and value==name[0].lower()+name[1:]
print(len(variants),"quantity kinds roundtrip through independent sqlite")

schema=next(r.rglob("🚪️io/🪶️sqlite/📸️snapshot/🗄️.sql")).read_text()
db2=sqlite3.connect(":memory:");db2.executescript(schema)
for index,value in enumerate(w.values(),1): db2.execute("insert into vdi3805_curve_unit (id,curve_id,axis,symbol,quantity_kind,delta,si_factor,si_factor_ieee754_bits,si_factor_ieee754_class) values (?,?,0,?,?,0,1.0,0,?)",(index,index,"u",value,"finite"))
print(len(w),"quantity kinds accepted by actual SQL table")

try:
 db2.execute("insert into vdi3805_curve_unit (id,curve_id,axis,symbol,quantity_kind,delta,si_factor,si_factor_ieee754_bits,si_factor_ieee754_class) values (100,100,0,?, ?,0,1.0,0,?)",("u","notAQuantity","finite"))
 raise AssertionError("unknown quantity was accepted")
except sqlite3.IntegrityError: pass
print("unknown quantity rejected")
