"""🧷 Create the bounded native supervisor candidate delta against exact nq inputs."""
from difflib import unified_diff
from hashlib import sha256
import json
from pathlib import Path

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
base=generated/"nq"
body=base/"tree"
manifest=json.loads((base/"stage.json").read_bytes())["bases"]
supervisor=next(path for path in manifest if path.endswith("/🛟️supervise/🦀️.rs"))
tests=next(path for path in manifest if path.endswith("/🛟️supervise/🧪️tests/🦀️.rs"))
schema=next(path for path in manifest if path.endswith("/🛡️resilience/🧬️schema/🔣️.json"))
pins={
    supervisor:"e5a18c36ddc4207ac46c79dc2d6f50018d7b95bbc1ebe5780308ab43bb449b75",
    tests:"960adc42b5c156dc8bd5a8ba62e29cd702bf6264a445ed4deb0f5dc842ef138b",
    schema:"b85a62a5581abcad385355a9b1bc4407ba887870b15b054189d18b1910f1e3d9",
}

def pinned(path):
    """🔏 Require exact nq bytes before composing its next candidate."""
    raw=(body/path).read_bytes()
    if sha256(raw).hexdigest()!=pins[path]:
        raise ValueError(f"unreviewed candidate input {path}")
    return raw.decode("utf8")

def policy_schema(source):
    """📜 Retain the script report contract and close the optional native evidence object."""
    prior='    "nativeReadinessPolicy": {\n     "type": "integer",\n     "const": 1\n    }'
    policy_names=("roster","workerObservation","workerFleet","workerSummary")
    wire={"type":"object","additionalProperties":False,"required":["version","policies"],
          "properties":{"version":{"const":1},"policies":{"type":"object","additionalProperties":False,
            "required":list(policy_names),"properties":{key:{"$ref":"#/definitions/Sha256"} for key in policy_names}}}}
    if source.count(prior)!=1: raise ValueError("unexpected self-check wire preimage")
    rendered=json.dumps(wire,ensure_ascii=False,indent=1).splitlines()
    replacement='    "nativeReadinessPolicy": '+rendered[0]+"\n"+"\n".join("    "+line for line in rendered[1:])
    updated=source.replace(prior,replacement)
    assert json.loads(updated)["definitions"]["SelfCheck"]["properties"]["nativeReadinessPolicy"]==wire
    return updated

def main():
    """📦 Save only the reviewed delta and staged schema test input."""
    before={n:pinned(n) for n in pins}
    marker="fn short(digest: &str)"
    if before[supervisor].count(marker)!=1: raise ValueError("unknown supervisor insertion")
    after={
        supervisor:before[supervisor].replace(marker,(ticket/"native-supervisor-evidence.rs.txt").read_text()+"\n"+marker),
        tests:before[tests]+"\n"+(ticket/"native-supervisor-evidence-test.rs.txt").read_text(),
        schema:policy_schema(before[schema]),
    }
    diff="".join(line for path in before for line in unified_diff(
        before[path].splitlines(keepends=True),after[path].splitlines(keepends=True),
        fromfile=f"a/{path}",tofile=f"b/{path}"))
    target=generated/"native-supervisor-attestation"
    target.mkdir(exist_ok=True)
    for name,value in (("overlay.patch",diff),("resilience-self-check.json",after[schema])):
        with (target/name).open("x",encoding="utf-8") as output: output.write(value)
    print(json.dumps({"files":len(after),"patchSha256":sha256(diff.encode()).hexdigest(),
      "wireSchemaSha256":sha256(after[schema].encode()).hexdigest(),"baseDigests":list(pins.values())}))

if __name__=="__main__":
    main()
