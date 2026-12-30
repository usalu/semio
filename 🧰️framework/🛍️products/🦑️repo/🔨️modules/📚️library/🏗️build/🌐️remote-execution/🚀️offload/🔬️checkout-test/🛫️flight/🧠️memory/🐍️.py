"""🧠️ Independent model of the remembered time a worker is behind since: reads the schema (`Policy`) and the vectors given as arguments and prints both answers as JSON.
@see ./🧬️schema/🔣️.json
@see ./🧪️vectors.json
"""
import json,sys
POLICY=json.load(open(sys.argv[1],encoding="utf-8"))["definitions"]["Policy"]["const"]
VECTORS=json.load(open(sys.argv[2],encoding="utf-8"))

def moment(value):
    return type(value) in (int,float) and value==int(value) and 0<value<=2**53-1

def since(remembered,now):
    return int(remembered) if moment(remembered) and remembered<=now else now

def stored(text):
    if len(text.encode())>POLICY["maximumBytes"]:return None
    try:value=json.loads(text)
    except ValueError:return None
    if not isinstance(value,dict) or set(value)!={"version","sinceMs"} or value["version"]!=1:return None
    return int(value["sinceMs"]) if moment(value["sinceMs"]) else None

print(json.dumps({"since":[since(row["remembered"],VECTORS["nowMs"]) for row in VECTORS["since"]],"stored":[stored(row["text"]) for row in VECTORS["stored"]]}))
