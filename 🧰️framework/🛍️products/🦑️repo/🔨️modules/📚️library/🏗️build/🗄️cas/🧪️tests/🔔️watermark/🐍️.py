import json,sys
rows=json.load(sys.stdin)["rows"]
out=[]
for store,cap,high,free,reserve in rows:
    if free is not None and reserve is not None and free<reserve:
        out.append(["sweep","volume-reserve",reserve-free]);continue
    if store is None:
        out.append(["measure","unknown-store",0]);continue
    start=cap*high
    if store>cap:out.append(["sweep","store-cap",store-start])
    elif store>start:out.append(["sweep","store-start",store-start])
    else:out.append(["idle","fits",0])
print(json.dumps(out))
