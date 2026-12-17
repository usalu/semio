"""🩺️ Stage a read-only check for unreachable lease metadata."""
import json
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source = generated / "wgpu-mounted-canvas-scene-clip-candidate-dec13-lease-doctor-dependencies-peer.zip"
assert sha256(source.read_bytes()).hexdigest() == "8c185ccd0746166d6eec0d92e5501d7382882a3c083bb01c12018ce164805677"
paths = json.loads((ticket / "worker-lease-doctor-paths-dec13.json").read_text())
bases, files = {}, {}

def digest(data):
    return sha256(data).hexdigest()

def once(s, before, after):
    assert s.count(before) == 1, (before, s.count(before))
    return s.replace(before, after, 1)

with ZipFile(source) as archive:
    manifest = json.loads(archive.read("manifest.json"))
    assert not manifest["guardFailures"]
    for path in [*paths[:5], paths[-1]]:
        base = manifest["effective"][path]["sha256"]
        data = archive.read("peer/" + base)
        assert digest(data) == base
        bases[path] = base
        files[path] = data.decode()

schema = dict(type="string", const="unreachable")
path = paths[2]
start = files[path].index('    "PartitionFacts":')
end = files[path].index('    "StorageFacts":', start)
section = once(files[path][start:end], '      "properties": {\n', '      "properties": {\n        "leaseMetadata": ' + json.dumps(schema) + ',\n')
files[path] = files[path][:start] + section + files[path][end:]

path = paths[0]
files[path] = once(files[path], "fn partition(ctx: &Ctx", """/// 🩺️ Confirms that the lease reserve entry cannot be resolved on consecutive observations.
fn lease_metadata_unreachable(mut lookup: impl FnMut() -> Result<bool, std::io::ErrorKind>, mut advertised: impl FnMut() -> bool) -> bool {
    (0..2).all(|_| match lookup() {
        Ok(regular) => !regular,
        Err(std::io::ErrorKind::NotFound) => advertised(),
        Err(_) => true,
    })
}

fn probe_lease_metadata(directory: &Path) -> bool {
    let schema = Json::parse(include_str!("../../../../../../../🔨️modules/🏃️process/🔒️leases/📦️metadata/🧬️schema/🔣️.json")).unwrap_or(Json::Null);
    let Some(name) = schema.g("properties").g("filename").g("const").as_str() else { return false };
    let entry = directory.join(name);
    lease_metadata_unreachable(
        || fs::symlink_metadata(&entry).map(|metadata| metadata.is_file()).map_err(|error| error.kind()),
        || fs::read_dir(directory).ok().is_some_and(|entries|
            entries.take(64).any(|entry| entry.is_ok_and(|entry| entry.file_name() == name))),
    )
}

fn partition(ctx: &Ctx""")
files[path] = once(files[path], '    let mut facts = Json::obj().with("id", Json::str(id)).with("state", Json::str(state));',
  '''    let mut facts = Json::obj().with("id", Json::str(id)).with("state", Json::str(state));
    if id == "leases" && matches!(state, "mounted" | "directory") && probe_lease_metadata(&mount.join("data")) {
        facts.set("leaseMetadata", Json::str("unreachable"));
    }''')

path = paths[1]
files[path] = once(files[path], '            if part.g("image").s() == "damaged"',
  '''            if id == "leases" && part.g("leaseMetadata").s() == "unreachable" {
                sink.add("storage.lease-metadata-unreachable", "error", id, pid.clone(), None);
            }
            if part.g("image").s() == "damaged"''')

path = paths[3]
rule = {
    "area":"storage", "owner":"storage", "severities":["error"], "data":["partition"],
    "title":{"en":"The {partition} volume cannot resolve its lease metadata","de":"Das Volume {partition} kann seine Lease-Metadaten nicht auflösen"},
    "detail":{"en":"Two read-only observations found the reserve entry inaccessible, invalid, or listed without usable file metadata. Cache cleanup needs access to lease state to protect active work.",
              "de":"Zwei schreibgeschützte Prüfungen fanden den Reserveeintrag unzugänglich, ungültig oder ohne nutzbare Dateimetadaten. Die Cache-Bereinigung benötigt Zugriff auf den Lease-Zustand, um laufende Arbeit zu schützen."},
    "fix":{"kind":"ask","command":"repo doctor --facts --only=storage","note":{"en":"Verify the backing and preserve the lease state before recovery.","de":"Vor der Wiederherstellung das Medium prüfen und den Lease-Zustand sichern."}}
}
existing = json.loads(files[path])
ask = next(row["fix"] for row in existing.values() if row["fix"]["kind"] == "ask")
assert rule["fix"].keys() == ask.keys(), ask
row = json.dumps({"storage.lease-metadata-unreachable":rule},ensure_ascii=False,indent=2).splitlines()[1:-1]
files[path] = once(files[path], '  "storage.image-damaged":', "\n".join(row) + ',\n  "storage.image-damaged":')

path = paths[4]
files[path] = once(files[path], 'image:"ok"|"damaged"|"none";needBytes?', 'image:"ok"|"damaged"|"none";leaseMetadata?:"unreachable";needBytes?')

name = "worker-lease-metadata-doctor-dec13"
out = generated / (name + ".zip")
index = dict(version=1,id=name,lane="agent",bases=bases,outputs={path:digest(code.encode()) for path,code in files.items()})
with ZipFile(out,"x") as archive:
    for key, data in {"stage.json":json.dumps(index,ensure_ascii=False,sort_keys=True),
                      **{"tree/"+p:code for p,code in files.items()}}.items():
        archive.writestr(ZipInfo(key),data.encode(),compress_type=ZIP_DEFLATED)
print(name,digest(out.read_bytes()),len(files))
