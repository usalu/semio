from pathlib import Path
import io, json, tarfile

root=Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798')
path=next(root.rglob('🧭️edit-rules/🦀️.rs'))
data=path.read_bytes();stamp=path.stat().st_mtime_ns;s=data.decode()
anchor='    set_field: &[\n'
assert s.count(anchor)==1 and 'path: "envelopePressureTest"' not in s
rules=''.join(f'        SetFieldRule {{ path: "{field}", kind: "{kind}", selectors: &[], value: "value" }},\n' for field,kind in [('envelopePressureTest','change-envelope-pressure-test'),('siteWind','change-site-wind'),('steadyPressure','change-steady-pressure')])
s=s.replace(anchor,anchor+rules)
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup=Path('/Users/ueli/.cache/semio-norms-custody/din16798-edit-rules-pre-recovery-20261213T2056Z.tar.gz')
assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
    info=tarfile.TarInfo(str(path));info.size=len(data);info.mtime=path.stat().st_mtime
    dest.addfile(info,io.BytesIO(data))
assert path.read_bytes()==data and path.stat().st_mtime_ns==stamp
path.write_text(s)
print('restored three pressure edit rules',backup)
