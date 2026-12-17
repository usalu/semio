from pathlib import Path
import io, json, tarfile
root=Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798')
path=next(root.rglob('🧬️schema/🔺️diff/🛰️.proto'))
data=path.read_bytes();stamp=path.stat().st_mtime_ns;s=data.decode()
package='package semio.s.norm.din16798.diff;\n'
assert s.count(package)==1 and s.count('syntax = "proto3";\n')==1
s=s.replace(package,'').replace('syntax = "proto3";\n','syntax = "proto3";\n'+package)
assert json.loads(Path('.cache/f/sync.json').read_text())['enabled'] is False
backup=Path('/Users/ueli/.cache/semio-norms-custody/din16798-proto-pre-package-fix-20261213T2100Z.tar.gz')
assert not backup.exists()
with tarfile.open(backup,'w:gz') as dest:
    info=tarfile.TarInfo(str(path));info.size=len(data);info.mtime=path.stat().st_mtime
    dest.addfile(info,io.BytesIO(data))
assert path.read_bytes()==data and path.stat().st_mtime_ns==stamp
path.write_text(s)
print('moved existing package before declarations',backup)
