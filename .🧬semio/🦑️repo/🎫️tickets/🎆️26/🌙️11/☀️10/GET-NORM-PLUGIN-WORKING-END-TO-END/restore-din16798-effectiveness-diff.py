from pathlib import Path
import io,json,tarfile
r=Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798'); names=('🦀️.rs','🔣️.json','🟦️.ts','🛰️.proto','🔗️.graphql');paths={n:next(r.rglob('🧬️schema/🔺️diff/'+n)) for n in names};before={p:p.read_bytes() for p in paths.values()};stamps={p:p.stat().st_mtime_ns for p in before};changes={}
def sub(s,old,new):
    assert s.count(old)==1,(old[:90],s.count(old));return s.replace(old,new)
for name,p in paths.items():
    s=before[p].decode()
    if name=='🦀️.rs':
        anchor='local_thermal_comfort: semio_s_artifact_norm_din16798_model::LocalThermalComfortEvidence => clear_local_thermal_comfort } }'
        s=sub(s,anchor,'local_thermal_comfort: semio_s_artifact_norm_din16798_model::LocalThermalComfortEvidence => clear_local_thermal_comfort, ventilation_effectiveness: f64 => clear_ventilation_effectiveness, ventilation_effectiveness_reference: String => clear_ventilation_effectiveness_reference } }')
    elif name=='🔣️.json':
        doc=json.loads(s);assert json.dumps(doc,ensure_ascii=False,indent=2)+'\n'==s;props=doc['$defs']['Din16798ZonePatch']['properties']
        for key,kind in [('ventilationEffectiveness','number'),('clearVentilationEffectiveness','boolean'),('ventilationEffectivenessReference','string'),('clearVentilationEffectivenessReference','boolean')]:
            assert key not in props;props[key]={'anyOf':[{'type':kind},{'type':'null'}]}
        s=json.dumps(doc,ensure_ascii=False,indent=2)+'\n'
    elif name=='🟦️.ts':
        anchor='  clearLocalThermalComfort: boolean | null;\n}'
        s=sub(s,anchor,'  clearLocalThermalComfort: boolean | null;\n  ventilationEffectiveness: number | null;\n  clearVentilationEffectiveness: boolean | null;\n  ventilationEffectivenessReference: string | null;\n  clearVentilationEffectivenessReference: boolean | null;\n}')
        anchor='clearLocalThermalComfort: normWireDefault(normWireNullable(normWireBoolean), () => null) });'
        s=sub(s,anchor,'clearLocalThermalComfort: normWireDefault(normWireNullable(normWireBoolean), () => null), ventilationEffectiveness: normWireDefault(normWireNullable(normWireNumber), () => null), clearVentilationEffectiveness: normWireDefault(normWireNullable(normWireBoolean), () => null), ventilationEffectivenessReference: normWireDefault(normWireNullable(normWireString), () => null), clearVentilationEffectivenessReference: normWireDefault(normWireNullable(normWireBoolean), () => null) });')
    elif name=='🛰️.proto':
        old=next(Path('.cache/f/lost/1796962172309-000011-g1-server').rglob('🔺️diff/🛰️.proto')).read_text();lines=''.join(l for l in old.splitlines(keepends=True) if 'ventilation_effectiveness' in l)
        assert len(lines.splitlines())==4;s=sub(s,'  optional bool clear_unoccupied_ventilation = 22;\n','  optional bool clear_unoccupied_ventilation = 22;\n'+lines)
    else:
        old=next(Path('.cache/f/lost/1796962172309-000009-g1-server').rglob('🔺️diff/🔗️.graphql')).read_text();lines=''.join(l for l in old.splitlines(keepends=True) if 'ventilationEffectiveness' in l or 'VentilationEffectiveness' in l)
        assert len(lines.splitlines())==4;s=sub(s,'  clearLocalThermalComfort: Boolean\n','  clearLocalThermalComfort: Boolean\n'+lines)
    changes[p]=s
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup=Path('/Users/ueli/.cache/semio-norms-custody/din16798-effectiveness-diff-pre-recovery-20261213T2130Z.tar.gz');assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
    for path,data in before.items():
        info=tarfile.TarInfo(str(path));info.size=len(data);info.mtime=path.stat().st_mtime;dest.addfile(info,io.BytesIO(data))
assert all(p.read_bytes()==b and p.stat().st_mtime_ns==stamps[p] for p,b in before.items())
for path,value in changes.items():path.write_text(value)
print('recovered zone effectiveness diff',backup)
