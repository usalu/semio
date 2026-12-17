from pathlib import Path
import difflib, io, json, tarfile

base=Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798')
root=next(base.rglob('⚖️checks/🦀️.rs'))
unit=next(base.rglob('🧮️units/🦀️.rs'))
evaluation=next(base.rglob('🌀️vent-and-envelope-evaluation/🦀️.rs'))
prior=next(Path('.cache/f/lost/1796954987750-000005-g1-server').rglob('🌀️vent-and-envelope-evaluation/🦀️.rs'))
paths=(root,unit,evaluation);before={p:p.read_bytes() for p in paths};stamps={p:p.stat().st_mtime_ns for p in paths}
changes={}
s=before[root].decode();anchor='#[path = "🌀️vent-and-envelope-evaluation/🦀️.rs"]'
addition='#[path = "🌬️envelope-airflow/🦀️.rs"]\nmod envelope_airflow;\n#[path = "🌬️envelope-airflow/report.rs"]\nmod envelope_airflow_report;\npub use envelope_airflow_report::{documented_envelope_leakage, documented_site_wind};\n\n#[path = "🌀️single-zone-pressure/🦀️.rs"]\nmod single_zone_pressure;\n#[path = "🌀️single-zone-pressure/report.rs"]\nmod steady_pressure_report;\n\n'
assert s.count(anchor)==1 and 'mod steady_pressure_report;' not in s
changes[root]=s.replace(anchor,addition+anchor)
s=before[unit].decode(); anchor='const ENVELOPE_READS: [&str; 7] = ['
assert s.count(anchor)==1
changes[unit]=s.replace(anchor,'const ENVELOPE_READS: [&str; 10] = ["envelopePressureTest", "siteWind", "steadyPressure", ')
a=before[evaluation].decode().splitlines(keepends=True); b=prior.read_text().splitlines(keepends=True); edits=[]
for op,i,j,k,l in difflib.SequenceMatcher(None,a,b,autojunk=False).get_opcodes():
    value=''.join(b[k:l])
    if 'append_documented_airflow_inputs' in value or 'The recorded steady condition supports' in value:
        edits.append((i,j,value))
assert len(edits)==2
for i,j,value in reversed(edits): a[i:j]=[value]
changes[evaluation]=''.join(a)
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup=Path('/Users/ueli/.cache/semio-norms-custody/din16798-pressure-reports-pre-recovery-20261213T2058Z.tar.gz')
assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
    for path,data in before.items():
        info=tarfile.TarInfo(str(path));info.size=len(data);info.mtime=path.stat().st_mtime
        dest.addfile(info,io.BytesIO(data))
assert all(p.read_bytes()==b and p.stat().st_mtime_ns==stamps[p] for p,b in before.items())
for path,value in changes.items():path.write_text(value)
print('recovered pressure reports and incremental dependencies',backup)
