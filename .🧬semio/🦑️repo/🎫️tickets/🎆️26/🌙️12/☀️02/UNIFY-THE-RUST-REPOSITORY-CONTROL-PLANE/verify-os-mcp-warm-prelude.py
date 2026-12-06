"""🔍 Independently verify the authored native warm response from the JSON-RPC corpus."""

import json
from pathlib import Path
import sys

gateway=Path(sys.argv[1])
policy=json.loads((gateway/"🧬️schema/🔣️.json").read_bytes())["definitions"]["NativePrelude"]["const"]
versions=json.loads((gateway.parent.parent/"🧭️protocol/🧬️schema/🗓️versions.json").read_bytes())
instructions=json.loads((gateway.parent.parent/"🧭️protocol/🧬️schema/📜️instructions.json").read_bytes())
vectors=json.loads((gateway/"🧪️tests/🔣️.json").read_bytes())["nativePrelude"]

def reply(chunks):
    wire="".join(chunks).encode()
    if len(wire)>policy["maximumBytes"] or b"\n" not in wire:
        return None
    try:
        request=json.loads(wire.split(b"\n",1)[0].decode("utf-8"))
    except (UnicodeDecodeError,json.JSONDecodeError):
        return None
    if not isinstance(request,dict) or request.get("jsonrpc")!="2.0" or request.get("method")!="initialize":
        return None
    request_id=request.get("id")
    if not (isinstance(request_id,str) or isinstance(request_id,int) and not isinstance(request_id,bool) and abs(request_id)<=2**53-1):
        return None
    params=request.get("params")
    preferred=params.get("protocolVersion") if isinstance(params,dict) else None
    return {"jsonrpc":"2.0","id":request_id,"result":{
        "protocolVersion":preferred if preferred in versions else versions[0],
        "capabilities":{"tools":{"listChanged":True},"resources":{"listChanged":True,"subscribe":True},"prompts":{"listChanged":True}},
        "serverInfo":policy["server"],"instructions":instructions+"\n"+policy["instructionsSuffix"]}}

expected=[]
for row in vectors:
    observed=reply(row["lines"])
    compact=None if observed is None else {"id":observed["id"],"protocolVersion":observed["result"]["protocolVersion"]}
    assert compact==row["answer"],row["name"]
    expected.append(observed)
print(json.dumps(expected,ensure_ascii=False))
