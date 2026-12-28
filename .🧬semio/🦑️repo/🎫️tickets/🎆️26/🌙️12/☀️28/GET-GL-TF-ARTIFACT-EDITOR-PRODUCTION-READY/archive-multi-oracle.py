import io, json, posixpath, zipfile
from pathlib import Path
p=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/🚪️io/🎬️scene-assembly/📦️package/🧵️intake/🧭️preflight/🧪️tests/multi.json")
corpus=json.loads(p.read_text())
for case in corpus["cases"]:
    with zipfile.ZipFile(io.BytesIO(bytes(case["archive"]))) as archive:
        entries=archive.infolist()
        assert len(entries)==len(case["members"])==2
        for entry,expected in zip(entries,case["members"],strict=True):
            assert entry.filename==expected["path"]
            assert archive.read(entry)==expected["content"].encode()
        normalized=[posixpath.normpath(entry.filename) for entry in entries]
        assert (len(set(normalized)) != len(normalized)) == case["duplicate"]
        assert sum(entry.file_size for entry in entries)==case["totalBytes"]
        document=json.loads(archive.read(entries[0])); assert document["buffers"][0]["byteLength"]==len(archive.read(entries[1]))
        if not case["duplicate"]: assert document["buffers"][0]["uri"]==entries[1].filename
        if case["name"]=="unicode-page-split":
            raw=archive.read(entries[0]); u=case["unicodeOffset"]; e=case["escapeOffset"]
            assert raw[u:u+2]=="é".encode() and raw[e:e+2]==b"\\u"
            assert u+1==4096 and e+1==8192 and document["extras"]["marker"].endswith("a")
print("Python zipfile verified mixed-method members, CRCs, totals and normalized duplicate")
