"""🧩 Compose reviewed native attestation deltas in memory against exact live baselines."""
import argparse
from difflib import unified_diff
from hashlib import sha256
import json
from pathlib import Path
import re
import runpy

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
root=ticket.parents[6]
nq=generated/"nq"
stage=json.loads((nq/"stage.json").read_bytes())["bases"]
apply=runpy.run_path(str(ticket/"native-hold-stage.py"))["apply"]
prefix="🧰️framework/🛍️products/🦑️repo/"


def digest(raw):
    """🔏 Identify exact input and output bytes."""
    return sha256(raw).hexdigest()


def read(path,wanted):
    """📌 Refuse a changed or escaping input instead of rebasing silently."""
    if path.is_symlink() or not path.resolve().is_relative_to(root):
        raise ValueError(f"unowned input {path.name}")
    raw=path.read_bytes()
    if wanted is not None and digest(raw)!=wanted:
        raise ValueError(f"changed input {path.name}")
    return raw


def deltas(path,wanted):
    """🧭 Decode a reviewed unified diff without materializing its destinations."""
    seen=set()
    for part in re.split(r"(?m)(?=^--- a/)",read(path,wanted).decode()):
        if not part:
            continue
        before,after,*hunks=part.splitlines(keepends=True)
        name=before.removeprefix("--- a/").removesuffix("\n")
        if (not before.startswith("--- a/") or after!=f"+++ b/{name}\n" or
                name!="Cargo.lock" and not name.startswith(prefix) or
                any(field in ("",".","..") for field in name.split("/")) or name in seen):
            raise ValueError("unapproved native patch destination")
        seen.add(name)
        yield name,hunks


def main():
    """📦 Assemble a review patch only; never apply it to a checkout or stage."""
    cli=argparse.ArgumentParser(description=__doc__)
    cli.add_argument("--bootstrap",metavar="REVIEWED_SHA256")
    args=cli.parse_args()
    if args.bootstrap is not None and not re.fullmatch(r"[a-f0-9]{64}",args.bootstrap):
        cli.error("bootstrap review SHA-256 required")
    before={n:read(root/n,h).decode() for n,h in stage.items()}
    original=generated/"native-qualification-combined.patch"
    original_sha="d4ecf61e2284ba51dd692c65ac0992ebc167cc87b5576a219e87d7a8f60a37fa"
    after={n:apply(before[n],hunks) for n,hunks in deltas(original,original_sha)}
    if set(after)!=set(stage) or any(read(nq/"tree"/n,digest(value.encode())).decode()!=value for n,value in after.items()):
        raise ValueError("nq differs from its reviewed patch")
    producer_map=json.loads((generated/"native-policy-owner-producer-on-nq-base.json").read_bytes())
    producer=generated/"native-policy-owner-producer-on-nq.patch"
    layers=[
        (producer,"1b156316b634f604ffc13380d1b343d8d31a538917ee7e17ac2653f6e30aae3d",producer_map),
        (generated/"native-supervisor-attestation/overlay.patch","6c21f87982fcd1134efcb3f24206b8632929eeb2ef0b0a30cb544f0c3221c01f",None),
    ]
    if args.bootstrap:
        layers.append((generated/"native-policy-bootstrap.patch",args.bootstrap,None))
    touched=set()
    stats=[]
    for path,sha,expected in layers:
        names=set()
        for name,hunks in deltas(path,sha):
            if name in touched:
                raise ValueError(f"overlapping follow-up layers on {name}")
            if expected is not None:
                pin=expected[name]["sha256"]
                if name not in before:
                    before[name]=read(root/name,pin).decode()
                    after[name]=before[name]
                if digest(after[name].encode())!=pin:
                    raise ValueError(f"producer base mismatch on {name}")
            elif name not in after:
                raise ValueError("late delta also needs an explicit base pin")
            after[name]=apply(after[name],hunks)
            if after[name]==before[name]:
                raise ValueError(f"layer unexpectedly removed original change on {name}")
            names.add(name)
        if expected is not None and names!=set(expected):
            raise ValueError("producer layer path mismatch")
        touched.update(names)
        stats.append({"patch":path.name,"sha256":sha,"files":len(names)})
    for name in before:
        read(root/name,digest(before[name].encode()))
    patch="".join(line for name in sorted(after) for line in unified_diff(
        before[name].splitlines(keepends=True),after[name].splitlines(keepends=True),
        fromfile=f"a/{name}",tofile=f"b/{name}"))
    title=f"native-attestation-composite-{args.bootstrap[:12]}" if args.bootstrap else "native-attestation-partial"
    out=generated/title
    out.mkdir(exist_ok=True)
    metadata={"compiled":False,"productionAuthority":False,"files":len(after),"patchSha256":digest(patch.encode()),
              "layers":stats,"preimages":{name:digest(value.encode()) for name,value in before.items()},
              "results":{name:digest(value.encode()) for name,value in after.items()}}
    for name,value in (("overlay.patch",patch),("preimages.json",json.dumps(metadata,ensure_ascii=False))):
        with (out/name).open("x",encoding="utf-8") as file:file.write(value)
    print(json.dumps({key:metadata[key] for key in ("files","patchSha256","layers","compiled","productionAuthority")}))

if __name__=="__main__":
    main()
