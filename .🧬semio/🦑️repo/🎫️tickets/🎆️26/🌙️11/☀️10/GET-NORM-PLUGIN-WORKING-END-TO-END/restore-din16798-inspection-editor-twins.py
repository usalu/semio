from pathlib import Path
import difflib, io, json, tarfile
archive=tarfile.open('/Users/ueli/.cache/semio-norms-custody/g1-m08-working-tree-20261213T175608Z.tar.gz')
suffixes=('🧬️schema/📸️snapshot/🛰️.proto','🧬️schema/📸️snapshot/🔗️.graphql','🧬️schema/🧬️mutations/🧭️edit-rules/🦀️.rs','✏️editor/🏷️field-meta/🦀️.rs')
names=[m.name for m in archive.getmembers() if 'din16798' in m.name and any(m.name.endswith(x) for x in suffixes)]
assert len(names)==4
paths=[Path(n) for n in names];before={p:p.read_bytes() for p in paths};stamps={p:p.stat().st_mtime_ns for p in paths};changes={}
for path in paths:
    a=before[path].decode().splitlines(keepends=True);b=archive.extractfile(str(path)).read().decode().splitlines(keepends=True);edits=[]
    for op,i,j,k,l in difflib.SequenceMatcher(None,a,b,autojunk=False).get_opcodes():
        value=''.join(b[k:l])
        if op=='insert' and 'distribution_state = 21;' in value: edits.append((i,j,value))
        elif op=='insert' and '  distributionState: String' in value: edits.append((i,j,value))
        elif op=='insert' and '"distributionState" => { let state = optional_text()?' in value: edits.append((i,j,value))
        elif op=='insert' and '"distributionState" => Some(FieldSpec::choice' in value:
            value=''.join(x for x in value.splitlines(keepends=True) if '"onSiteMeasurementCount" => Some(' not in x)
            edits.append((i,j,value))
        elif op=='replace' and '].inspectionEvidence.' in value and 'EDIT_RULES.can_set_field(path)' in value: edits.append((i,j,value))
        elif op=='replace' and value.startswith('use semio_s_plugin_norm_app_surface::{NormFieldChoice, FieldSpec, FieldKind, FieldRange, UnitId};'):
            edits.append((i,j,value.replace('FieldKind, FieldRange,','FieldKind,')))
    expected=3 if 'field-meta' in str(path) else 1
    assert len(edits)==expected,(str(path),len(edits))
    for i,j,value in reversed(edits):a[i:j]=[value]
    changes[path]=''.join(a)
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup=Path('/Users/ueli/.cache/semio-norms-custody/din16798-inspection-editor-pre-recovery-20261213T2117Z.tar.gz')
assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
    for path,data in before.items():
        info=tarfile.TarInfo(str(path));info.size=len(data);info.mtime=path.stat().st_mtime
        dest.addfile(info,io.BytesIO(data))
assert all(p.read_bytes()==b and p.stat().st_mtime_ns==stamps[p] for p,b in before.items())
for path,value in changes.items():path.write_text(value)
print('recovered inspection twin and editor dispatch cohort; optional integer field metadata remains pending',backup)
