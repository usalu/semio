"""📦 Check a private proposal pack and emit an unissued official Land manifest."""
from pathlib import Path
from hashlib import sha256
from zipfile import ZipFile
import json, os, stat, sys
from guarded_pack_normalize_dec13 import normalize,MAX_BYTES

ticket=Path(__file__).parent
generated=ticket/'🗑️generated'
if sys.argv[1:]==['--scene-pan-admission']:
    archive=generated/'wgpu-mounted-canvas-scene-pan-admission-candidate-dec13.zip'
    expected='bf96473b098c049c5cca6bce147d8209be9133890c6ed84f9d0629ac62e4b49c'
    capture='wgpu-mounted-canvas-scene-pan-admission-candidate-dec13-scene-pan-admission-final-peer.zip'
    label='guarded-draw-scene-pan-admission'
elif sys.argv[1:]==['--read-only-router-dock']:
    archive=generated/'wgpu-mounted-canvas-scene-only-router-dock-candidate-dec13.zip'
    expected='157ec2a6a9070c57c1a4e92a6b5c2cc6ff3635e2bad67a88ab0355d39f6e60e0'
    capture='wgpu-mounted-canvas-scene-only-router-dock-candidate-dec13-scene-only-final-peer.zip'
    label='guarded-draw-read-only-router-dock'
elif sys.argv[1:]==['--effective-frame']:
    archive=generated/'wgpu-mounted-canvas-effective-frame-candidate-dec13.zip'
    expected='047ee87d2efc928b21cd9a9d015bee1affebb22f047d79d2307aa4eaa264e6e2'
    capture='wgpu-mounted-canvas-effective-frame-candidate-dec13-effective-frame-final-peer.zip'
    label='guarded-draw-effective-frame'
elif sys.argv[1:]==['--native-dock']:
    archive=generated/'wgpu-mounted-canvas-dock-native-candidate-dec13.zip'
    expected='cebc8e04b4a5a03a7c69de4f8642f24e9a565472cec2ea98a8d199cf8c9938b0'
    capture='wgpu-mounted-canvas-dock-native-candidate-dec13-dependencies-peer.zip'
    label='guarded-draw-native-dock'
elif sys.argv[1:]==['--projection']:
    archive=generated/'wgpu-mounted-canvas-dock-projection-dec13.zip'
    expected='01ae09966bc0d171c66f24c4fdbad9dcc90ebdac25faf4191d3303d14c767f02'
    capture='wgpu-mounted-canvas-dock-projection-dec13-dependencies-peer.zip'
    label='guarded-draw-projection'
elif sys.argv[1:]==['--dock']:
    archive=generated/'wgpu-mounted-canvas-dock-path-candidate-dec13.zip'
    expected='2b9d23713ec239874721041a3732c9d5fb879b5760642f436b54e24e88796554'
    capture='wgpu-mounted-canvas-dock-path-candidate-dec13-dependencies-peer.zip'
    label='guarded-draw-dock'
elif not sys.argv[1:]:
    archive=generated/'wgpu-mounted-canvas-coordinator-lock-dec13.zip'
    expected='965af43959851d68abcbbcab075baf9bbf7ee5d044aeeb2598be63227b52c897'
    capture='wgpu-mounted-canvas-coordinator-lock-dec13-land1017-peer.zip'
    label='guarded-draw'
else: raise SystemExit('usage: normalize-guarded-draw-pack-dec13.py [--dock|--projection|--native-dock|--effective-frame|--read-only-router-dock|--scene-pan-admission]')
def unique(pairs):
    result={}
    for key,value in pairs:
        if key in result: raise ValueError('duplicate JSON key')
        result[key]=value
    return result
class ZipPayload:
    def __init__(self,archive):
        self.archive=archive
        infos=archive.infolist(); names=[info.filename for info in infos]
        if len(names)!=len(set(names)) or names.count('stage.json')!=1: raise ValueError('duplicate archive entries')
        self.payload={info.filename[5:]:info for info in infos if info.filename.startswith('tree/')}
        if len(self.payload)+1!=len(infos): raise ValueError('unexpected archive entry')
        if sum(info.file_size for info in self.payload.values())>MAX_BYTES: raise ValueError('archive budget')
    def entries(self):return list(self.payload)
    def read(self,path):
        info=self.payload[path]; mode=info.external_attr>>16
        if info.create_system!=3 or stat.S_IFMT(mode) not in (0,stat.S_IFREG): raise ValueError('non-file or unqualified-mode payload')
        return self.archive.read(info),bool(mode&0o111)

with archive.open('rb') as handle:
    before=os.fstat(handle.fileno()); data_hash=sha256()
    for part in iter(lambda:handle.read(1024*1024),b''):data_hash.update(part)
    if data_hash.hexdigest()!=expected:raise ValueError('proposal identity mismatch')
    handle.seek(0)
    with ZipFile(handle) as bundle:
        if bundle.getinfo('stage.json').file_size>1024*1024:raise ValueError('manifest budget')
        raw=bundle.read('stage.json')
        if len(raw)>1024*1024:raise ValueError('manifest budget')
        proposal=json.loads(raw,object_pairs_hook=unique)
        if proposal.get('deletes',[]):raise ValueError('unexpected deletion')
        official,rows=normalize(proposal,ZipPayload(bundle))
    after=os.fstat(handle.fileno())
    if (before.st_dev,before.st_ino,before.st_size,before.st_mtime_ns,before.st_ctime_ns)!=(after.st_dev,after.st_ino,after.st_size,after.st_mtime_ns,after.st_ctime_ns):raise ValueError('archive changed during capture')
with ZipFile(generated/capture) as guard:
    report=json.loads(guard.read('manifest.json'),object_pairs_hook=unique)
    if report['guardFailures']:raise ValueError('coordinator guard mismatch')
    for row in rows:
        entry=report['effective'].get(row['path'],{})
        base=entry.get('sha256') if entry.get('operation')=='put' else None
        if row['base']!=base:raise ValueError('coordinator base mismatch')
manifest=generated/(label+'-official-manifest-dec13.json')
mapping=generated/(label+'-normalized-mapping-dec13.json')
manifest.write_text(json.dumps(official,ensure_ascii=False,indent=2)+'\n')
mapping.write_text(json.dumps({'proposal':expected,'coordinator_snapshot':report['snapshot'],'events':report['eventCount'],'rows':rows},ensure_ascii=False,indent=2)+'\n')
print('official manifest',sha256(manifest.read_bytes()).hexdigest(),'entries',len(rows),'changed',sum(row['changed'] for row in rows),'bytes',sum(row['bytes'] for row in rows))
