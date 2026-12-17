#!/usr/bin/env python3
"""🔏️ Independently compute the admission wire fingerprint from the authored schema."""
import hashlib,json,sys

def canonical(value):
    if isinstance(value,dict): return {key:canonical(item) for key,item in sorted(value.items()) if not (key in {"description","title","$comment"} and isinstance(item,str))}
    if isinstance(value,list): return [canonical(item) for item in value]
    return value

with open(sys.argv[1],encoding="utf-8") as source:
    definitions=json.load(source)["definitions"]
wire={name:definitions[name] for name in definitions["WireProtocolV1"]["const"]}
print(hashlib.sha256(json.dumps(canonical(wire),ensure_ascii=False,separators=(",",":")).encode()).hexdigest())
