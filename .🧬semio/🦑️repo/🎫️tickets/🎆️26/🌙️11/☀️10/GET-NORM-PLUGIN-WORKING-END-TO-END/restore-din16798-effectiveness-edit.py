from pathlib import Path
import io,json,tarfile
r=Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798');rules=next(r.rglob('🧬️mutations/🧭️edit-rules/🦀️.rs'));meta=next(r.rglob('✏️editor/🏷️field-meta/🦀️.rs'));before={p:p.read_bytes() for p in (rules,meta)};stamps={p:p.stat().st_mtime_ns for p in before};s=before[rules].decode()
anchor='    set_field: &[\n';assert s.count(anchor)==1
rows='        SetFieldRule { path: "zones[].ventilationEffectiveness", kind: "change-zone-ventilation-effectiveness", selectors: &[SelectorKey::Id("zoneId")], value: "newVentilationEffectiveness" },\n        SetFieldRule { path: "zones[].ventilationEffectivenessReference", kind: "change-zone-ventilation-effectiveness-reference", selectors: &[SelectorKey::Id("zoneId")], value: "newVentilationEffectivenessReference" },\n'
s=s.replace(anchor,anchor+rows)
anchor='        if let Some((row_path, field)) = path.split_once(".monthlyFanEvidence.") {'
branch='''        if let Some((row_path, field)) = path.rsplit_once('.') {
            if matches!(field, "ventilationEffectiveness" | "ventilationEffectivenessReference") {
                let zones: Vec<&str> = document.zones.iter().map(|zone| zone.id.as_str()).collect();
                if let Some(zone_id) = row_position(row_path, "zones", 0, &zones)? {
                    use semio_framework_value::DslValue;
                    let mutation = match (field, value) {
                        ("ventilationEffectiveness", DslValue::Null) => Din16798Mutation::ClearZoneVentilationEffectiveness(crate::clear_zone_ventilation_effectiveness::ClearZoneVentilationEffectiveness { zone_id }),
                        ("ventilationEffectiveness", DslValue::Number(n)) if n.as_f64().is_finite() => Din16798Mutation::ChangeZoneVentilationEffectiveness(crate::change_zone_ventilation_effectiveness::ChangeZoneVentilationEffectiveness { zone_id, new_ventilation_effectiveness: n.as_f64() }),
                        ("ventilationEffectivenessReference", DslValue::Null) => Din16798Mutation::ClearZoneVentilationEffectivenessReference(crate::clear_zone_ventilation_effectiveness_reference::ClearZoneVentilationEffectivenessReference { zone_id }),
                        ("ventilationEffectivenessReference", DslValue::String(text)) => Din16798Mutation::ChangeZoneVentilationEffectivenessReference(crate::change_zone_ventilation_effectiveness_reference::ChangeZoneVentilationEffectivenessReference { zone_id, new_ventilation_effectiveness_reference: text.clone() }),
                        _ => return Err("invalid ventilation effectiveness evidence".into()),
                    };
                    return Ok(vec![mutation]);
                }
            }
        }
'''
assert s.count(anchor)==1;s=s.replace(anchor,branch+anchor)
old=next(Path('.cache/f/lost/1796965606809-000005-g1-m06').rglob('✏️editor/🏷️field-meta/🦀️.rs')).read_text();lines=''.join(l for l in old.splitlines(keepends=True) if '"ventilationEffectiveness" => Some(' in l or '"ventilationEffectivenessReference" => Some(' in l);assert len(lines.splitlines())==2
m=before[meta].decode();anchor='        "inspectionEvidence" => Some(FieldSpec::new("Inspection evidence", "Inspektionsnachweise")),';assert m.count(anchor)==1;m=m.replace(anchor,lines+anchor)
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup=Path('/Users/ueli/.cache/semio-norms-custody/din16798-effectiveness-edit-pre-recovery-20261213T2132Z.tar.gz');assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
    for p,b in before.items():
        info=tarfile.TarInfo(str(p));info.size=len(b);info.mtime=p.stat().st_mtime;dest.addfile(info,io.BytesIO(b))
assert all(p.read_bytes()==b and p.stat().st_mtime_ns==stamps[p] for p,b in before.items())
rules.write_text(s);meta.write_text(m)
print('recovered effectiveness edits and bilingual metadata',backup)
