from pathlib import Path
import io, json, tarfile
norm=Path('✏️s/🔌️plugins/📕️norm')
field=next((norm/'📇️registry').rglob('🔖️field-meta/🦀️.rs'))
properties=next((norm/'📇️registry').rglob('🧾️properties/🦀️.rs'))
tests=next((norm/'📇️registry').rglob('🧾️properties/🧪️tests/🔬️unit/🦀️.rs'))
din=next((norm/'🗿️artifacts/🌬️din16798').rglob('✏️editor/🏷️field-meta/🦀️.rs'))
paths=(field,properties,tests,din);before={p:p.read_bytes() for p in paths};stamps={p:p.stat().st_mtime_ns for p in paths}; changes={}
def replace(s,old,new):
    assert s.count(old)==1,old
    return s.replace(old,new)
s=before[field].decode();s=replace(s,'    Int,\n    Bool,','    Int,\n    OptionalInt,\n    Bool,');changes[field]=s
s=before[properties].decode()
s=replace(s,'        (Some(FieldKind::Int), _) => FieldControl::Int,','        (Some(FieldKind::Int), _) => FieldControl::Int,\n        (Some(FieldKind::OptionalInt), _) => FieldControl::Quantity { unit: UnitDisplay::plain() },')
s=replace(s,'        (FieldControl::Int, _) => 0,','        (FieldControl::Int, _) | (_, Some(FieldSpec { kind: FieldKind::OptionalInt, .. })) => 0,')
s=replace(s,'    let optional_measurement = (field.path.starts_with("zones[")','    let sampling_count = field.path.ends_with(".inspectionEvidence.onSiteMeasurementCount");\n    let optional_measurement = sampling_count || (field.path.starts_with("zones[")')
s=replace(s,'        let clear = tree_item_with_action(format!("{row_id}.clear"), norm_ui_label(chrome("Clear measurement", "Messwert löschen", locale))?, None, norm_action(controller_id, "setField", Some(args))?)?;','        let label = if sampling_count { chrome("Clear measurement count", "Anzahl der Messungen löschen", locale) } else { chrome("Clear measurement", "Messwert löschen", locale) };\n        let clear = tree_item_with_action(format!("{row_id}.clear"), norm_ui_label(label)?, None, norm_action(controller_id, "setField", Some(args))?)?;')
changes[properties]=s
old=next(Path('.cache/f/lost/1796984309073-000033-g1-m05').rglob('🧾️properties/🧪️tests/🔬️unit/🦀️.rs')).read_text();start=old.index('#[test]\nfn optional_integer_uses_a_blank_capable_zero_precision_control()');test=old[start:];assert test.count('fn optional_integer_uses_a_blank_capable_zero_precision_control')==1
s=before[tests].decode();assert 'fn optional_integer_uses_a_blank_capable_zero_precision_control' not in s;changes[tests]=s+'\n'+test
s=before[din].decode();s=replace(s,'{NormFieldChoice, FieldSpec, FieldKind, UnitId}', '{NormFieldChoice, FieldSpec, FieldKind, FieldRange, UnitId}')
old=next(Path('.cache/f/lost/1796965606809-000005-g1-m06').rglob('✏️editor/🏷️field-meta/🦀️.rs')).read_text(); line=next(l for l in old.splitlines(keepends=True) if '"onSiteMeasurementCount" => Some(' in l)
anchor='        "inspectionEvidence" => Some(FieldSpec::new("Inspection evidence", "Inspektionsnachweise")),'
assert s.count(anchor)==1 and '"onSiteMeasurementCount" => Some(' not in s;s=s.replace(anchor,line+anchor);changes[din]=s
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup=Path('/Users/ueli/.cache/semio-norms-custody/norm-optional-integer-pre-recovery-20261213T2122Z.tar.gz');assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
    for path,data in before.items():
        info=tarfile.TarInfo(str(path));info.size=len(data);info.mtime=path.stat().st_mtime
        dest.addfile(info,io.BytesIO(data))
assert all(p.read_bytes()==b and p.stat().st_mtime_ns==stamps[p] for p,b in before.items())
for path,value in changes.items():path.write_text(value)
print('restored optional integer and test in four owners',backup)
