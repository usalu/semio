import base64, json, sqlite3, struct, zlib, pathlib, hashlib

root = pathlib.Path(".")
ticket = root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/PROCESS-END-TO-END"
audit = json.loads((ticket / "🗑️generated/rust-includes.json").read_text())
items = {next(name for name in ("raster-texture-reuse", "raster-source-range", "decode-shape", "prepared-rasters") if name in row["target"]): row for row in audit["missing"] if row["source"].find("📺️renderer") >= 0 and any(name in row["target"] for name in ("raster-texture-reuse", "raster-source-range", "decode-shape", "prepared-rasters"))}
expected_hash = {"raster-texture-reuse":"1cfa24231f1a839014ab662a5b35308ec95e6c6704ba2b712d2a46f3bc3c4d40", "raster-source-range":"1cfa24231f1a839014ab662a5b35308ec95e6c6704ba2b712d2a46f3bc3c4d40", "decode-shape":"0d4e84a51bceef00cd63046fc4e085c1dd508af8fbc31a6adb728789faa1fd7c", "prepared-rasters":"c1000c14851ec257333d39e981ed00a563904783b2c12006ee76836576414d56"}
assert set(items) == set(expected_hash)
for name, row in items.items():
    assert hashlib.sha256((root / row["source"]).read_bytes()).hexdigest() == expected_hash[name]
    assert not (root / row["target"]).exists()
reuse = "shared\tfirst\tkey-a\tkey-a\t1\nshared\tsecond\tkey-b\tkey-a\t0\nrefused\tdenied\t-\t-\t1\nrefused\tstill-denied\tkey-c\t-\t0\nseparate\tother\tkey-d\tkey-d\t1\n"
spans = "plain\t[[\"a\",\"data:image/png;base64,AA==\"]]\ta\tdata:image/png;base64,AA==\tshared\nescaped\t[[\"a\",\"data:image/png;base64,\\u0041A==\"]]\ta\tdata:image/png;base64,AA==\tinline\nabsent\t[[\"a\",\"data:image/png;base64,AA==\"]]\tother\t-\tmissing\nduplicate\t[[\"a\",\"one\"],[\"a\",\"two\"]]\ta\t-\tmissing\ntrailing\t[[\"a\",\"one\"]]x\ta\t-\tmissing\n"
prepared = {"ready":[["a","texture-one"],["b","texture-two"]], "order":["a","missing","b","a"], "painted":["texture-one","texture-two","texture-one"]}
def chunk(kind, data):
    payload = kind + data
    return struct.pack(">I", len(data)) + payload + struct.pack(">I", zlib.crc32(payload))
pixels = bytes([255,0,0,255,0,255,0,128])
png = bytes.fromhex("89504e470d0a1a0a") + chunk(b"IHDR",struct.pack(">IIBBBBB",2,1,8,6,0,0,0)) + chunk(b"IDAT",zlib.compress(b"\x00"+pixels)) + chunk(b"IEND",b"")
decode = "data:image/png;base64,"+base64.b64encode(png).decode()+"\nwidth\theight\trgba\n2\t1\t255,0,0,255,0,255,0,128\n1\t1\trefused\n1\t2\trefused\n3\t1\trefused\n0\t1\trefused\n"
db=sqlite3.connect(":memory:")
db.execute("create table cache(asset text primary key, key text)")
for line in reuse.splitlines():
    asset,layer,admitted,key,offers=line.split("\t")
    known=db.execute("select key from cache where asset=?",(asset,)).fetchone()
    if known is None:
        db.execute("insert into cache values (?,?)",(asset,None if admitted=="-" else admitted))
        actual, count = (None if admitted=="-" else admitted), 1
    else: actual,count=known[0],0
    assert (actual,int(count)) == (None if key=="-" else key,int(offers))
for line in spans.splitlines():
    name,lane,asset,uri,kind=line.split("\t")
    try:
        rows=json.loads(lane)
        assert len({r[0] for r in rows})==len(rows)
        got=dict(rows).get(asset)
    except (ValueError, AssertionError): got=None
    assert (got if got is not None else "-")==uri
    assert (got is None) == (kind=="missing")
    if got is not None: assert (json.dumps(got, ensure_ascii=False)[1:-1] in lane) == (kind=="shared")
db.execute("create table ready(asset text, key text)")
db.executemany("insert into ready values (?,?)",prepared["ready"])
db.execute("create table layer(pos int, asset text)")
db.executemany("insert into layer values (?,?)",enumerate(prepared["order"]))
assert [r[0] for r in db.execute("select ready.key from layer join ready using(asset) order by layer.pos")] == prepared["painted"]
assert png[:8] == bytes.fromhex("89504e470d0a1a0a") and zlib.decompress(png[41:-16]) == b"\x00"+pixels
payloads={"raster-texture-reuse":reuse,"raster-source-range":spans,"decode-shape":decode,"prepared-rasters":json.dumps(prepared,indent=2)+"\n"}
for name,row in items.items():
    with (root / row["target"]).open("x") as f: f.write(payloads[name])
generated=ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
(generated / "renderer-raster-oracle.png").write_bytes(png)
print("PASS: new raster vectors; independent SQLite checks, JSON/PNG structure and source hashes")
