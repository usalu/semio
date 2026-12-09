import json, sqlite3, sys
cases=json.load(sys.stdin)["cases"]
db=sqlite3.connect(":memory:")
result={}
for row in cases:
 s=row["state"] or {}; h=s.get("host") or {}
 verdict=db.execute("""select case
  when :stamp is null or :now-:stamp>6000 or :stamp>:now+1000 or :available is null or :pressure is null or :pressure not in ('normal','warn','critical') then 'unavailable'
  when :available<=2048 then 'available'
  when :pressure='critical' or (:pressure='warn' and :swap>=32) then 'pressure'
  when :pressure='warn' and :swap is null then 'unavailable'
  else 'continue' end""", dict(stamp=s.get("atMs"), now=row["now"], available=h.get("availableMegabytes"), pressure=h.get("pressure"), swap=h.get("swapOutMegabytesPerSecond"))).fetchone()[0]
 result[row["id"]]=verdict
json.dump(result,sys.stdout)
