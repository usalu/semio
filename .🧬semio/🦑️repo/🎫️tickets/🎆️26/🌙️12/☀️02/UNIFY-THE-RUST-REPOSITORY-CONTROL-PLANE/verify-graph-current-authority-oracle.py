"""🔐 Independently compute the graph authority digests."""
import hashlib,json,sys
f=json.load(sys.stdin);out={}
for name in ("actual","private"):
 x=f[name];compact=lambda value:json.dumps(value,ensure_ascii=False,separators=(",",":"));h=lambda value:hashlib.sha256(compact(value).encode()).hexdigest()
 rows=[[r["kind"],r["path"],r["fact"] if r["kind"]=="stamp" else r["fact"]["sha256"]] for r in x["rows"]];rows.sort(key=lambda r:(r[1],str(r[2])))
 out[name]={"identity":h([f["identityFormat"],x["providers"]]),"implementation":h(rows)}
out["variants"]=[h([f["identityFormat"],row["providers"]]) for row in f["variants"]]
print(compact(out))
