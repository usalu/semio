import io, json, sys, zipfile
case=json.load(open(sys.argv[1]))
with zipfile.ZipFile(io.BytesIO(bytes(case["archive"]))) as archive:
    assert archive.namelist()==["model.gltf"]
    wire=archive.read("model.gltf")
expected=(case["prefix"]+"x"*case["padding"]+case["suffix"]).encode()
assert wire==expected and len(wire)==case["length"] and len(wire)>case["spanLimit"]
value=json.loads(wire)
assert value["asset"]["version"]=="2.0" and value["extras"]["padding"]=="x"*case["padding"]
print("zipfile and json verified the cross-page original member")
