"""🧷 Store a normalized Draw payload at short digest addresses for a future Land owner."""
from hashlib import file_digest,sha256
import json
from pathlib import Path
import re
import stat
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ticket=Path(__file__).resolve().parent
generated=ticket/'🗑️generated'
mode=sys.argv[1] if len(sys.argv)>1 else 'dock'
candidate_name,expected_bundle,expected_manifest,directory={
    'dock':('wgpu-mounted-canvas-dock-path-candidate-dec13',
        '2b9d23713ec239874721041a3732c9d5fb879b5760642f436b54e24e88796554',
        '89289781fd1fe2900629f901eef0c9e201cb0ce0bfda6904ab4ebd2d097cb4bd','ldp'),
    'projection':('wgpu-mounted-canvas-dock-projection-dec13',
        '01ae09966bc0d171c66f24c4fdbad9dcc90ebdac25faf4191d3303d14c767f02',
        'e61e56318e0c140d52494ce0ce61f15e9e418145750ea05a52c9a1794f9a0893','ldp2'),
    'native-dock':('wgpu-mounted-canvas-dock-native-candidate-dec13',
        'cebc8e04b4a5a03a7c69de4f8642f24e9a565472cec2ea98a8d199cf8c9938b0',
        'de279db2a640b2b074c8a43e59d9212227e9bab99212c1ea5534a70edfadabf3','ldp3'),
    'effective-frame':('wgpu-mounted-canvas-effective-frame-candidate-dec13',
        '047ee87d2efc928b21cd9a9d015bee1affebb22f047d79d2307aa4eaa264e6e2',
        '94bd96eea4aa6720f1573311593c12317dc3449a5dc83f54b1ca6355b46960ad','ldp4'),
    'read-only-router-dock':('wgpu-mounted-canvas-scene-only-router-dock-candidate-dec13',
        '157ec2a6a9070c57c1a4e92a6b5c2cc6ff3635e2bad67a88ab0355d39f6e60e0',
        'e2940f62d1e98a2e44f55195b619950247adeac53aae4a2b937661b9ee6f480d','ldp5'),
    'scene-pan-admission':('wgpu-mounted-canvas-scene-pan-admission-candidate-dec13',
        'bf96473b098c049c5cca6bce147d8209be9133890c6ed84f9d0629ac62e4b49c',
        'e536401628d21f7abe5a89bfb36133fe1c41489441bb18ac9680d6595ab589a6','ldp6'),
}[mode]
candidate=generated/(candidate_name+'.zip')
mapping_path=generated/f'guarded-draw-{mode}-normalized-mapping-dec13.json'
manifest_path=generated/f'guarded-draw-{mode}-official-manifest-dec13.json'
mapping_bytes=mapping_path.read_bytes()
manifest_bytes=manifest_path.read_bytes()
mapping=json.loads(mapping_bytes)
manifest=json.loads(manifest_bytes)
assert sha256(manifest_bytes).hexdigest()==expected_manifest
with candidate.open('rb') as stream:
    assert file_digest(stream,'sha256').hexdigest()==mapping['proposal']==expected_bundle
rows={r['path']:r for r in mapping['rows']}
assert len(rows)==len(mapping['rows']) and {p:r['base'] for p,r in rows.items()}==manifest['bases']
assert manifest['deletes']==[]
destination=generated/directory
assert not destination.exists()

def address(root,digest):
    assert re.fullmatch('[a-f0-9]{64}',digest)
    path=root/'b'/digest
    assert len(str(path.absolute()).encode('utf-16-le'))//2<=256
    return path

def verify(path,digest,length):
    entry=path.lstat()
    assert stat.S_ISREG(entry.st_mode) and entry.st_size==length
    with path.open('rb') as stream:
        assert file_digest(stream,'sha256').hexdigest()==digest

with TemporaryDirectory(dir=generated,prefix='ldp-') as scratch:
    bundle=Path(scratch)/'ready'
    (bundle/'b').mkdir(parents=True)
    by_digest={}
    with ZipFile(candidate) as archive:
        stage=json.loads(archive.read('stage.json'))
        assert stage['bases']==manifest['bases'] and set(stage['outputs'])==set(rows)
        entries=[entry for entry in archive.namelist() if entry.startswith('tree/')]
        assert sorted(entries)==sorted('tree/'+p for p in rows)
        for path,row in rows.items():
            digest=row['after']
            assert stage['outputs'][path]==digest and row['changed']==(row['base']!=digest)
            physical=address(bundle,digest)
            source=archive.getinfo('tree/'+path)
            assert source.file_size==row['bytes']
            if not row['changed']:
                with archive.open(source) as stream:
                    assert file_digest(stream,'sha256').hexdigest()==digest
                continue
            with archive.open(source) as stream:
                checksum=sha256()
                if digest not in by_digest:
                    with physical.open('xb') as output:
                        while block:=stream.read(1<<16):
                            checksum.update(block)
                            output.write(block)
                    by_digest[digest]=row['bytes']
                else:
                    while block:=stream.read(1<<16):
                        checksum.update(block)
            assert checksum.hexdigest()==digest
            assert by_digest[digest]==row['bytes']

    assert len(list((bundle/'b').iterdir()))==len(by_digest)
    for digest,length in by_digest.items():
        verify(address(bundle,digest),digest,length)
        address(destination,digest)

    exemplar=next(iter(by_digest))
    length=by_digest[exemplar]
    corrupt=Path(scratch)/'corrupt'
    original=address(bundle,exemplar).read_bytes()
    assert original
    corrupt.write_bytes(bytes((original[0]^1,))+original[1:])
    try:
        verify(corrupt,exemplar,length)
    except AssertionError:
        pass
    else:
        raise AssertionError('mutated payload verified against original digest')

    (bundle/'stage.json').write_bytes(manifest_bytes)
    (bundle/'mapping.json').write_bytes(mapping_bytes)
    (bundle/'bundle.json').write_text(json.dumps(dict(
        version=1,proposal=mapping['proposal'],stage_sha256=sha256(manifest_bytes).hexdigest(),
        mapping_sha256=sha256(mapping_bytes).hexdigest(),coordinator_snapshot=mapping['coordinator_snapshot'],
        coordinator_events=mapping['events'],stored_blobs=len(by_digest),stored_bytes=sum(by_digest.values()),
        issued=False),sort_keys=True,indent=2)+'\n')
    bundle.rename(destination)

for digest,length in by_digest.items():
    verify(address(destination,digest),digest,length)
print(json.dumps(dict(stage=manifest['id'],rows=len(rows),changed=sum(r['changed'] for r in rows.values()),
    blobs=len(by_digest),bytes=sum(by_digest.values()),longest_path=max(len(str(address(destination,d).absolute()).encode('utf-16-le'))//2 for d in by_digest),
    corrupted_payload_refused=True,issued=False)))
