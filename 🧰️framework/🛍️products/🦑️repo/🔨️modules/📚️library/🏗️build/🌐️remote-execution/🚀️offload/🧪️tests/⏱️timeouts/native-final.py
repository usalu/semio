import json,sys
for row in json.load(open(sys.argv[1],encoding="utf-8")):
    target=row["target"] or ""
    wasm=target=="wasm32-wasip2" and "cdylib" in row["types"]
    native=not target.startswith("wasm") and row["primary"] and "link" in row["emit"] and (not row["types"] or any(t in ("bin","cdylib","dylib","staticlib") for t in row["types"]))
    assert (wasm or native)==row["long"],row
print("ok")
