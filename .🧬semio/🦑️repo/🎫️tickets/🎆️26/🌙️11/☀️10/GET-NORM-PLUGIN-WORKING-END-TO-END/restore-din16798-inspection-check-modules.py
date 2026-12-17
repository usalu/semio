from pathlib import Path
import io, json, tarfile
r=Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798');p=next(r.rglob('⚖️checks/🦀️.rs'))
data=p.read_bytes();stamp=p.stat().st_mtime_ns;s=data.decode()
anchor='#[path = "🌬️envelope-airflow/🦀️.rs"]'
addition='#[path = "🔎️part-17-inspection/site-sampling.rs"]\nmod part_17_site_sampling;\n#[path = "🔎️part-17-inspection/central-pressure.rs"]\nmod part_17_central_pressure;\n\n'
assert s.count(anchor)==1 and 'mod part_17_site_sampling;' not in s
s=s.replace(anchor,addition+anchor)
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup=Path('/Users/ueli/.cache/semio-norms-custody/din16798-inspection-checks-pre-recovery-20261213T2117Z.tar.gz');assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
    info=tarfile.TarInfo(str(p));info.size=len(data);info.mtime=p.stat().st_mtime
    dest.addfile(info,io.BytesIO(data))
assert p.read_bytes()==data and p.stat().st_mtime_ns==stamp
p.write_text(s)
print('restored inspection report module declarations',backup)
