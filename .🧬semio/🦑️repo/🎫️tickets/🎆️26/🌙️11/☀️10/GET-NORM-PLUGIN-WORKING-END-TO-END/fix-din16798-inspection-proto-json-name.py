from pathlib import Path
import io, json, tarfile
r=Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798');p=next(r.rglob('🧬️schema/📸️snapshot/🛰️.proto'))
data=p.read_bytes();stamp=p.stat().st_mtime_ns;s=data.decode()
for field,number,name in [('cooling_specific_load_w_m2',96,'coolingSpecificLoadWm2'),('cooling_specific_capacity_w_m2',97,'coolingSpecificCapacityWm2')]:
    old=f'  optional double {field} = {number};';new=f'  optional double {field} = {number} [json_name = "{name}"];'
    assert s.count(old)==1;s=s.replace(old,new)
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup=Path('/Users/ueli/.cache/semio-norms-custody/din16798-inspection-proto-pre-json-name-20261213T2119Z.tar.gz');assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
    info=tarfile.TarInfo(str(p));info.size=len(data);info.mtime=p.stat().st_mtime
    dest.addfile(info,io.BytesIO(data))
assert p.read_bytes()==data and p.stat().st_mtime_ns==stamp
p.write_text(s)
print('recovered exact ProtoJSON names with unchanged tags',backup)
