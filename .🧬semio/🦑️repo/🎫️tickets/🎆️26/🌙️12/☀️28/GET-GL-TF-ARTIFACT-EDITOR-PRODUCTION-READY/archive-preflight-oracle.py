import io, json, sys, zipfile
law=json.load(open(sys.argv[1])); corpus=json.load(open(sys.argv[2]))
assert law["otherOrdinal"] != law["ordinal"] and law["nextEpoch"] > law["epoch"]
for name in law["selectedNames"]:
    case=next(row for row in corpus["cases"] if row["name"]==name)
    with zipfile.ZipFile(io.BytesIO(bytes(case["archive"]))) as archive:
        entries=[entry for entry in archive.infolist() if not entry.is_dir()]
        assert len(entries)==law["files"] and sum(entry.file_size for entry in entries)==law["rawBytes"]
        assert entries[0].filename == law["candidate"]
        assert law["priorName"] != entries[0].filename and law["priorBytes"] == 0
        assert len(archive.read(entries[0]))==law["rawBytes"]
        assert law["remainingTooSmall"] < law["rawBytes"]
    damaged=bytearray(case["archive"]); damaged[law["localSignatureCorruptionOffset"]] ^= 1
    try:
        with zipfile.ZipFile(io.BytesIO(damaged)) as archive:
            archive.read(archive.infolist()[0])
    except zipfile.BadZipFile:
        pass
    else:
        raise AssertionError("local signature mismatch was accepted")
print("Python zipfile verified stored/deflated preflight totals and quota")
