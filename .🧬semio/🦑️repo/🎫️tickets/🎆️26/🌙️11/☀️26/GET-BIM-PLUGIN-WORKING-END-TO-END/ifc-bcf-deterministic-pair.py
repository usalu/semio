from pathlib import Path
import hashlib, io, json, sqlite3, sys, zipfile, xml.etree.ElementTree as ET

try:
    import ifcopenshell
except ModuleNotFoundError:
    environments = Path(".cache/b/d/m/python/environments")
    candidates = sorted([*environments.glob("*/lib/python*/site-packages"), *environments.glob("*/Lib/site-packages")])
    site = next((path for path in candidates if (path / "ifcopenshell").is_dir()), None)
    if site is None: raise RuntimeError("The registered Python environment with IfcOpenShell is required")
    sys.path.insert(0, str(site))
    import ifcopenshell

T = Path(__file__).parent
G = T / "🗑️generated"
V = json.loads((T / "ifc-artifact-registry-vectors.json").read_text())
registry = {"sr-main": V["guidInputs"][0]["guid"], "w-b-south": V["guidInputs"][3]["guid"]}

def sha(data): return hashlib.sha256(data).hexdigest()
def pack(rows):
    out = io.BytesIO()
    with zipfile.ZipFile(out, "w", compression=zipfile.ZIP_STORED) as archive:
        for name, data in rows:
            info = zipfile.ZipInfo(name, (1980, 1, 1, 0, 0, 0))
            info.create_system = 3
            info.external_attr = 0o100644 << 16
            archive.writestr(info, data)
    return out.getvalue()

def parse_json(data):
    def unique(pairs):
        value = {}
        for key, item in pairs:
            if key in value: raise ValueError("duplicate JSON member")
            value[key] = item
        return value
    return json.loads(data, object_pairs_hook=unique)

def inspect_bcf(data):
    topics, comments, selected = set(), set(), []
    with zipfile.ZipFile(io.BytesIO(data)) as archive:
        names = archive.namelist()
        if len(names) != len(set(names)): raise ValueError("duplicate BCF member")
        for name in names:
            if name.endswith("markup.bcf"):
                root = ET.fromstring(archive.read(name))
                for node in root.findall("./Topic"):
                    guid = node.attrib["Guid"]
                    if guid in topics: raise ValueError("duplicate topic")
                    topics.add(guid)
                for node in root.findall("./Comment"):
                    guid = node.attrib["Guid"]
                    if guid in comments: raise ValueError("duplicate comment")
                    comments.add(guid)
            elif name.endswith(".bcfv"):
                root = ET.fromstring(archive.read(name))
                selected.extend(node.attrib["IfcGuid"] for node in root.iter() if "IfcGuid" in node.attrib)
    return topics, comments, selected

def verify(blob):
    with zipfile.ZipFile(io.BytesIO(blob)) as archive:
        entries = archive.infolist()
        if len(entries) != 3 or {row.filename for row in entries} != {"model.ifc", "issues.bcfzip", "receipt.json"}: raise ValueError("pair members")
        limits = {"model.ifc": 128 * 1024 * 1024, "issues.bcfzip": 64 * 1024 * 1024, "receipt.json": 4 * 1024 * 1024}
        if any(row.file_size > limits[row.filename] for row in entries): raise ValueError("member bound")
        receipt = parse_json(archive.read("receipt.json"))
        ifc, bcf = archive.read("model.ifc"), archive.read("issues.bcfzip")
    for key, data, name in [("ifc", ifc, "model.ifc"), ("bcf", bcf, "issues.bcfzip")]:
        if receipt[key] != {"path": name, "sha256": sha(data), "bytes": len(data)}: raise ValueError("member integrity")
    if receipt["dialect"] != "ifc4" or receipt["authored"] != registry: raise ValueError("fixture identity")
    model = ifcopenshell.file.from_string(ifc.decode("utf-8"))
    db = sqlite3.connect(":memory:")
    try:
        db.execute("create table identities (id text primary key, guid text unique not null)")
        db.executemany("insert into identities values (?, ?)", receipt["authored"].items())
        for guid in receipt["authored"].values():
            if len([entity for entity in model.by_type("IfcRoot") if entity.GlobalId == guid]) != 1: raise ValueError("IFC identity")
        topics, comments, selected = inspect_bcf(bcf)
        if topics != set(receipt["topics"]) or comments != set(receipt["comments"]): raise ValueError("BCF identities")
        if any(db.execute("select id from identities where guid = ?", (guid,)).fetchone() is None for guid in selected): raise ValueError("BCF component")
    finally: db.close()
    return receipt

ifc = (G / "ifc-bcf-synthetic.ifc").read_bytes()
with zipfile.ZipFile(G / "ifc-bcf-synthetic.bcfzip") as archive:
    bcf_rows = [(name, archive.read(name)) for name in sorted(archive.namelist())]
bcf = pack(bcf_rows)
topics, comments, selected = inspect_bcf(bcf)
assert len(topics) == 1 and len(comments) == 2 and len(selected) >= 2
receipt = {"version": 1, "dialect": "ifc4", "sourceRevision": "0" * 64, "ifc": {"path": "model.ifc", "sha256": sha(ifc), "bytes": len(ifc)}, "bcf": {"path": "issues.bcfzip", "sha256": sha(bcf), "bytes": len(bcf)}, "authored": registry, "topics": {guid: guid for guid in sorted(topics)}, "comments": {guid: guid for guid in sorted(comments)}}
encoded = json.dumps(receipt, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()
rows = [("model.ifc", ifc), ("issues.bcfzip", bcf), ("receipt.json", encoded)]
pair = pack(rows)
assert pair == pack(rows) and verify(pair) == receipt

bad_view = []
for name, data in bcf_rows:
    if name.endswith(".bcfv"):
        data = data.replace(selected[0].encode(), b"0000000000000000000000", 1)
    bad_view.append((name, data))
bad_bcf = pack(bad_view)
bad_receipt = dict(receipt, bcf={"path": "issues.bcfzip", "sha256": sha(bad_bcf), "bytes": len(bad_bcf)})
bad_encoded = json.dumps(bad_receipt, sort_keys=True, separators=(",", ":")).encode()
negative = {
    "modified IFC bytes": pack([("model.ifc", ifc + b"X"), *rows[1:]]),
    "rehashed foreign selection": pack([("model.ifc", ifc), ("issues.bcfzip", bad_bcf), ("receipt.json", bad_encoded)]),
    "duplicate archive member": pack(rows + [("model.ifc", ifc)]),
    "duplicate receipt key": pack([*rows[:2], ("receipt.json", encoded[:-1] + b',"version":1}')]),
}
for label, blob in negative.items():
    try: verify(blob)
    except (ValueError, KeyError, zipfile.BadZipFile): pass
    else: raise AssertionError("accepted " + label)
(G / "ifc-bcf-deterministic-pair.zip").write_bytes(pair)
(G / "ifc-bcf-deterministic-receipt.json").write_bytes(encoded)
print(json.dumps({"pairSha256": sha(pair), "ifcSha256": sha(ifc), "bcfSha256": sha(bcf), "bytes": len(pair), "negativeCases": list(negative)}, sort_keys=True))
