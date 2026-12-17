from pathlib import Path
import difflib, io, json, tarfile
archive=tarfile.open('/Users/ueli/.cache/semio-norms-custody/g1-m08-working-tree-20261213T175608Z.tar.gz')
suffixes=('🧬️schema/📸️snapshot/🦀️.rs','🧬️schema/📸️snapshot/🟦️.ts','🧬️schema/📸️snapshot/🔣️.json','🧬️schema/📸️snapshot/🛰️.proto','🧬️schema/📸️snapshot/🔗️.graphql')
names=[m.name for m in archive.getmembers() if 'din16798' in m.name and any(m.name.endswith(x) for x in suffixes)];assert len(names)==5
oldannex=next(Path('.cache/f/lost/1796955014406-000095-g1-server').rglob('📜️annex-parameters-and-parts/🦀️.rs'));annex=Path(str(oldannex).split('g1-server/',1)[1]);paths=[Path(n) for n in names]+[annex]
before={p:p.read_bytes() for p in paths};stamps={p:p.stat().st_mtime_ns for p in paths};changes={}
for path in paths:
    s=before[path].decode();old=(oldannex.read_text() if path==annex else archive.extractfile(str(path)).read().decode())
    if path==annex:
        ops=[x[0] for x in difflib.SequenceMatcher(None,s.splitlines(),old.splitlines(),autojunk=False).get_opcodes() if x[0]!='equal']
        assert ops==['insert']*5,ops
        s=old
    elif path.suffix=='.json':
        current=json.loads(s)['$defs']['ZoneDocument'];prior=json.loads(old)['$defs']['ZoneDocument'];names2=('ventilationEffectiveness','ventilationEffectivenessReference')
        assert all(n not in current['properties'] for n in names2)
        def fragment(name,value):
            rendered=json.dumps(value,ensure_ascii=False,indent=2)
            return '        '+json.dumps(name)+': '+rendered.replace('\n','\n        ')
        marker='    "ZoneDocument": ';start=s.index(marker)+len(marker);_,size=json.JSONDecoder().raw_decode(s[start:]);end=start+size;block=s[start:end]
        idx=block.rfind('\n      },\n      "x-semio-formats"');assert idx>0
        block=block[:idx]+',\n'+',\n'.join(fragment(n,prior['properties'][n]) for n in names2)+block[idx:]
        s=s[:start]+block+s[end:];assert all(n in json.loads(s)['$defs']['ZoneDocument']['properties'] for n in names2)
    elif path.suffix=='.rs':
        a=s.splitlines(keepends=True);b=old.splitlines(keepends=True);edits=[]
        for op,i,j,k,l in difflib.SequenceMatcher(None,a,b,autojunk=False).get_opcodes():
            value=''.join(b[k:l])
            if op=='insert' and ('pub ventilation_effectiveness:' in value or 'ventilation_effectiveness: None,' in value):edits.append((i,value))
        assert len(edits)==2
        for i,value in reversed(edits):a.insert(i,value)
        s=''.join(a)
    elif path.suffix=='.ts':
        a=s.splitlines(keepends=True);b=old.splitlines(keepends=True);edits=[]
        for op,i,j,k,l in difflib.SequenceMatcher(None,a,b,autojunk=False).get_opcodes():
            value=''.join(b[k:l])
            if op=='insert' and 'ventilationEffectiveness: number | null;' in value:edits.append((i,j,value))
        assert len(edits)==1
        for i,j,value in reversed(edits):a[i:j]=[value]
        prior=next(x for x in b if x.startswith('export const parseDin16798Zone:'))
        current=next(x for x in a if x.startswith('export const parseDin16798Zone:'))
        a[a.index(current)]=prior
        s=''.join(a)
    else:
        a=s.splitlines(keepends=True);b=old.splitlines(keepends=True);edits=[]
        for op,i,j,k,l in difflib.SequenceMatcher(None,a,b,autojunk=False).get_opcodes():
            value=''.join(b[k:l])
            if op=='insert' and ('ventilation_effectiveness = 25;' in value or 'ventilationEffectiveness: Float' in value):edits.append((i,value))
        assert len(edits)==1
        i,value=edits[0];a.insert(i,value);s=''.join(a)
    changes[path]=s
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup=Path('/Users/ueli/.cache/semio-norms-custody/din16798-effectiveness-model-pre-recovery-20261213T2125Z.tar.gz');assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
    for path,data in before.items():
        info=tarfile.TarInfo(str(path));info.size=len(data);info.mtime=path.stat().st_mtime;dest.addfile(info,io.BytesIO(data))
assert all(p.read_bytes()==b and p.stat().st_mtime_ns==stamps[p] for p,b in before.items())
for path,value in changes.items():path.write_text(value)
print('recovered annex and zone effectiveness model cohort',backup)
