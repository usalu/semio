"""🪢 Rebase a tree witness delta over the coordinator's exact two source heads."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile, ZipInfo, ZIP_DEFLATED
import json
ticket = Path(__file__).resolve().parent
out = ticket / '🗑️generated'
delta = out / 'canvas-tree-incarnation-delta-dec13.zip'
peer = out / 'canvas-tree-incarnation-delta-check-dec13-peer.zip'
digest = lambda b: sha256(b).hexdigest()
assert digest(delta.read_bytes()) == 'a48bcd09017647c3166fdab8de244c423bf03eb13d085d7b9eda8465acd11f41'
assert digest(peer.read_bytes()) == 'a8cc52f4d57565c23f2f11ac28a4b411ed573c876fee9ed2f15866522a606905'
core = "🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🌿️ui-tree-core-and-layout/🦀️.rs"
nodes = "🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🦀️.rs"
changes = [(core, '13fce2d17c2b1e0b3f2966ab752e858caf04d6eaeb02e20b2a4a2947b9f590c7', '03dd0349a917fa23881956a1d82507161a831e55b5ed097fd54b4c4dd6b79297', '    #[cfg(any(test, feature = "testkit"))]', '    #[cfg(feature = "testkit")]'), (nodes, '40db263c6aec53991da91887137499f5de5ddc7b6d01a23db0cffe6ac8787876', '327b7c2fdfef1db5a87e0269d5c52057202415115ede3ab2df83779f53bf146b', '#[cfg(test)]\n#[path = "../../../🧪️tests/🔬️targets-wgpu-tree-unit/🦀️.rs"]\nmod tests;\n', '')]
with ZipFile(delta) as old, ZipFile(peer) as snapshot:
    entries = {name:old.read(name) for name in old.namelist()}
    manifest = json.loads(entries['stage.json'])
    for path, old_hash, new_hash, before, after in changes:
        assert manifest['bases'][path] == old_hash
        assert path not in manifest['dependencies']
        live = snapshot.read('peer/' + new_hash)
        assert digest(live) == new_hash
        value = entries['tree/' + path].decode()
        assert value.count(before) == 1
        entries['tree/' + path] = value.replace(before, after, 1).encode()
        manifest['bases'][path] = new_hash
manifest['id'] = 'canvas-tree-incarnation-delta-rebased-dec13'
entries['stage.json'] = json.dumps(manifest,ensure_ascii=False,sort_keys=True).encode()
dest = out / (manifest['id'] + '.zip')
with ZipFile(dest,'w') as archive:
    for name,data in sorted(entries.items()):
        archive.writestr(ZipInfo(name),data,compress_type=ZIP_DEFLATED)
with ZipFile(dest) as archive:
    assert archive.testzip() is None
    assert all(archive.read(k) == v for k,v in entries.items())
print('paths',len(manifest['bases']),'sha256',digest(dest.read_bytes()))
