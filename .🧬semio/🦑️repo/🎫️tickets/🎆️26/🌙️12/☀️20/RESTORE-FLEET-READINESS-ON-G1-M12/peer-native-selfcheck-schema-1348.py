"""🧬 Add the native self-check envelope to an authenticated peer schema."""
import base64,copy,difflib,hashlib,json,re,runpy,subprocess
from pathlib import Path

ticket=Path(__file__).parent
generated=ticket/"🗑️generated"
source=runpy.run_path(str(ticket/"held-queue-working-delta.py"))
pinned=source["pinned"]
receipt=json.loads(pinned(generated/"authenticated-peer-selfcheck-schema-1347.json","2ab1b089d016e9fad520294d604af023fb8b678339a297db40ee50e936c5405e"))
row=receipt["records"][0]
if receipt["origin"]!="g1-server" or len(receipt["records"])!=1 or row["peerEqualsArchive"]:
    raise ValueError("unexpected peer schema preimage")
name=row["path"]
cmd=["repo","fleet","mesh","call","g1-server","read","--input="+json.dumps({"paths":[name]},ensure_ascii=False),"--json","--language=en"]
q=subprocess.run(cmd,capture_output=True,check=True,timeout=30)
if len(q.stdout)>192*1024:
    raise ValueError("peer schema response exceeded scope")
reply=next(json.loads(line) for line in q.stdout.splitlines() if line.startswith(b"{"))
entries=reply["result"]["rows"]
if not reply["ok"] or reply["result"].get("remaining") or len(entries)!=1 or entries[0]["path"]!=name:
    raise ValueError("peer reported a different schema")
raw=base64.b64decode(entries[0]["base64"],validate=True)
if len(raw)!=entries[0]["bytes"] or hashlib.sha256(raw).hexdigest()!=row["peerSha256"]:
    raise ValueError("peer schema moved")
original=json.loads(raw)
draft=copy.deepcopy(original)
definitions=draft["definitions"]
if any(x in definitions for x in ("PeerNativeSelfCheck","PeerNativeReadinessPolicy")):
    raise ValueError("peer already declares a native envelope")
wire=json.loads((ticket/"peer-native-owner-wire-1333.schema.json").read_bytes())["definitions"]["Evidence"]["properties"]["policies"]
definitions["PeerNativeReadinessPolicy"]={"type":"object","additionalProperties":False,"required":["version","policies"],
                                         "properties":{"version":{"const":2},"policies":wire}}
native=copy.deepcopy(definitions["SelfCheck"])
native["properties"]["nativeReadinessPolicy"]={"$ref":"#/definitions/PeerNativeReadinessPolicy"}
native["anyOf"]=[
    {"required":["nativeReadinessPolicy"],"properties":{"ok":{"const":True},"digest":{"$ref":"#/definitions/Sha256"},"error":{"const":None}}},
    {"properties":{"ok":{"const":False}},"not":{"required":["nativeReadinessPolicy"]}},
]
definitions["PeerNativeSelfCheck"]=native
before=raw.decode()
keys=list(re.finditer(r'"SelfCheck"\s*:\s*\{',before))
if len(keys)!=1:
    raise ValueError(f"unrecognized peer schema layout ({len(keys)} matching keys)")
at=keys[0].start()
line=before.rfind("\n",0,at)+1
indent=before[line:at]
additions={k:definitions[k] for k in ("PeerNativeReadinessPolicy","PeerNativeSelfCheck")}
middle=json.dumps(additions,ensure_ascii=False,indent=2).splitlines()[1:-1]
if not indent.strip():
    inserted="\n".join(indent+part[2:] for part in middle)+",\n"
    after=before[:line]+inserted+before[line:]
else:
    inserted=json.dumps(additions,ensure_ascii=False,separators=(",",":"))[1:-1]+","
    after=before[:at]+inserted+before[at:]
if json.loads(after)!=draft:
    raise ValueError("native schema addition changed the peer preimage")
patch="".join(difflib.unified_diff(before.splitlines(keepends=True),after.splitlines(keepends=True),f"a/{name}",f"b/{name}"))
for file,text in (("peer-native-selfcheck-schema-1348.json",after),("peer-native-selfcheck-schema-1348.patch",patch)):
    with (generated/file).open("x") as f:
        f.write(text)
print(json.dumps({"peerSha256":row["peerSha256"],"patchSha256":hashlib.sha256(patch.encode()).hexdigest(),"resultSha256":hashlib.sha256(after.encode()).hexdigest()}))
