"""🧮 Independently derive neutral trusted group owner digest vectors."""
import copy
import hashlib
import json
import struct
import sys

transport = json.load(open(sys.argv[1], encoding="utf-8"))["transport"]
names = ["none", "reorder", "source", "merged-path", "actor", "blake3", "receipt", "app", "unicode-app", "emoji-app", "two-apps", "interfaces", "codec", "component-size", "component-sha", "descriptor-sha", "actor-policy"]

def encode(value):
    out = bytearray(b"semio/hub/trusted-group-owner/v1\0")
    def field(data):
        out.extend(struct.pack(">Q", len(data)))
        out.extend(data)
    def text(data):
        field(data.encode("utf-8"))
    def digest(data):
        field(bytes.fromhex(data))
    def count(data):
        out.extend(struct.pack(">I", data))
    def file(data, component=False):
        text(data["path"])
        out.extend(struct.pack(">Q", data["byteLength"]))
        digest(data["sha256"])
        if component:
            digest(data["blake3"])
    digest(value["sourceCutDigest"])
    for key in ["pluginId", "packageId", "codecOwner"]:
        text(value[key])
    file(value["descriptor"])
    count(len(value["factories"]))
    for member in value["factories"]:
        text(member["component"])
        text(member["package"])
        count(len(member["apps"]))
        for app in member["apps"]:
            text(app)
        file(member["componentFile"], True)
        file(member["descriptorFile"])
        field((json.dumps(member["receipt"], ensure_ascii=False, indent=2) + "\n").encode("utf-8"))
        actor = member["browserActor"]
        for key in ["kind", "schema", "codegenPolicy", "path"]:
            text(actor[key])
        out.extend(struct.pack(">Q", actor["byteLength"]))
        for key in ["sha256", "sourceComponentSha256", "sourceDescriptorByteSha256", "policySha256"]:
            digest(actor[key])
        count(len(actor["importInterfaces"]))
        for interface in actor["importInterfaces"]:
            text(interface)
    return out

vectors = []
for name in names:
    value = copy.deepcopy(transport)
    if name == "reorder": value["factories"].reverse()
    elif name == "source": value["sourceCutDigest"] = "c" * 64
    elif name == "merged-path": value["descriptor"]["path"] = "packages/example/merged.semio"
    elif name == "actor": value["factories"][0]["browserActor"]["sha256"] = "9" * 64
    elif name == "blake3": value["factories"][0]["componentFile"]["blake3"] = "9" * 64
    elif name == "receipt": value["factories"][0]["receipt"]["provenanceSha256"] = "9" * 64
    elif name == "app": value["factories"][0]["apps"][0] = "example#alternate"
    elif name == "unicode-app": value["factories"][0]["apps"][0] = "exämple#画"
    elif name == "emoji-app": value["factories"][0]["apps"][0] = "example#📘"
    elif name == "two-apps": value["factories"][0]["apps"].append("example#extra")
    elif name == "interfaces": value["factories"][0]["browserActor"]["importInterfaces"].append("wasi:cli/stdout@0.2.0")
    elif name == "codec": value["codecOwner"] = "viewers"
    elif name == "component-size": value["factories"][0]["componentFile"]["byteLength"] = value["factories"][0]["receipt"]["wasmBytes"] = 9
    elif name == "component-sha":
        value["factories"][0]["componentFile"]["sha256"] = value["factories"][0]["receipt"]["wasmSha256"] = value["factories"][0]["browserActor"]["sourceComponentSha256"] = "9" * 64
    elif name == "descriptor-sha":
        value["factories"][0]["descriptorFile"]["sha256"] = value["factories"][0]["receipt"]["semanticDescriptorSha256"] = value["factories"][0]["browserActor"]["sourceDescriptorByteSha256"] = "9" * 64
    elif name == "actor-policy": value["factories"][0]["browserActor"]["policySha256"] = "9" * 64
    data = encode(value)
    vectors.append({"mutation": name, "bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()})
print(json.dumps({"vectors": vectors}, indent=2))
