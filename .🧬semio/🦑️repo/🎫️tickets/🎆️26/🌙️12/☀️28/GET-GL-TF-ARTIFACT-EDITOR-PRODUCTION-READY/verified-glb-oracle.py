import io, json, struct, sys, zipfile
cases=json.load(open(sys.argv[1]))["cases"]
for case in cases:
    archive=zipfile.ZipFile(io.BytesIO(bytes(case["archive"])))
    assert archive.namelist()==["model.glb"]
    try:
        glb=archive.read("model.glb")
        assert case["outcome"]=="ready" and glb==bytes(case["glb"])
    except zipfile.BadZipFile as error:
        assert case["outcome"]=="crc" and "CRC" in str(error)
        continue
    magic,version,length=struct.unpack_from("<III",glb)
    assert (magic,version,length)==(0x46546c67,2,len(glb))
    size,kind=struct.unpack_from("<II",glb,12)
    assert kind==0x4e4f534a and glb[20:20+size]==bytes(case["json"])
    json.loads(glb[20:20+size])
    at=20+size
    if case["bin"] is None: assert at==len(glb)
    else:
        size,kind=struct.unpack_from("<II",glb,at)
        assert kind==0x004e4942 and glb[at+8:at+8+size]==bytes(case["bin"]) and at+8+size==len(glb)
print("zipfile verified eight ZIP CRC and GLB range cases")
