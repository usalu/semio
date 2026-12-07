"""🔏️ Verify the held release source before building any target platform."""
from hashlib import file_digest, sha256
import json
import subprocess
from pathlib import Path


def source_materials(cut, requested):
    if not requested:
        raise ValueError("Selected release materials required")
    if cut.resolve(strict=True) != cut:
        raise ValueError("Release checkout must be a physical directory")
    for internal in (".snapshot.json", ".snapshot.rows"):
        member = cut / internal
        if not member.is_file() or member.resolve(strict=True) != member:
            raise ValueError(f"Physical release metadata required: {internal}")
    snapshot = json.loads((cut / ".snapshot.json").read_bytes())
    digest = sha256()
    observed = {}
    with (cut / ".snapshot.rows").open("rb") as rows:
        for row in rows:
            digest.update(row)
            fields = row.rstrip(b"\n").split(b"\t")
            if len(fields) != 4 or fields[0] != b"f":
                continue
            name = fields[1].decode("utf-8", errors="surrogateescape")
            if name not in requested:
                continue
            relative = Path(name)
            if relative.is_absolute() or ".." in relative.parts or name in observed:
                raise ValueError(f"Unambiguous checkout-relative release material required: {name}")
            member = cut / relative
            if not member.is_file() or member.resolve(strict=True) != member:
                raise ValueError(f"Physical release material required: {name}")
            with member.open("rb") as stream:
                observed[name] = file_digest(stream, "sha256").hexdigest()
            if observed[name] != requested[name] or observed[name] != fields[2].decode("ascii"):
                raise ValueError(f"Release material differs from settled source or sealed rows: {name}")
    fingerprint = digest.hexdigest()
    origin=Path(snapshot["origin"])
    if snapshot["digest"] != fingerprint or not origin.is_absolute() or cut.name != fingerprint[:12]:
        raise ValueError("Release snapshot directory, origin, receipt and rows must agree")
    if cut.parent != origin/".cache/s":
        checkout=next(path for path in Path(__file__).resolve().parents if (path/"Cargo.toml").is_file())
        placement=next(checkout.glob("🧰️framework/*/*process/*build/*checkout-snapshot/*short-base/🟦️.ts"))
        code="import {checkoutSnapshotShortBaseV1 as base} from "+json.dumps(placement.as_uri())+";console.log(JSON.stringify(base(process.argv[1])));"
        output=subprocess.check_output(["repo","--lang=en","tools","exec","--light","bun","--","-e",code,str(origin)],cwd=checkout,text=True)
        if cut.parent != Path(json.loads(output)):
            raise ValueError("Release snapshot directory differs from the declared placement")
    if observed != requested:
        raise ValueError(f"Selected release materials missing: {sorted(requested.keys() - observed.keys())}")
    return snapshot, observed


def verify_platform_source(cut, seal):
    data = seal.read_bytes()
    sealed = json.loads(data)
    snapshot, observed = source_materials(cut, sealed["materials"])
    if str(cut) != sealed["cut"] or sealed["receipt"] != snapshot:
        raise ValueError("The held checkout does not match the verified release source")
    return {"sourceDigest": snapshot["digest"], "lock": observed["Cargo.lock"], "sealSha256": sha256(data).hexdigest()}
