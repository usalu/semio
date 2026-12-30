from pathlib import Path
import json,subprocess
fixture=json.loads(Path(__file__).with_name('lowpoly-dependencies.json').read_text())
workspace='✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/Cargo.toml'
result=subprocess.run(['repo','tools','exec','--light','cargo','--','metadata','--offline','--locked','--no-deps','--format-version','1','--manifest-path',workspace],capture_output=True,text=True,check=True)
lines=result.stdout.splitlines()
metadata=json.loads(next(line for line in lines if line.startswith('{')))
package=next(package for package in metadata['packages'] if package['name']==fixture['crate'])
assert any(item['name']==fixture['dependency'] for item in package['dependencies'])
print('Cargo metadata confirms Lowpoly command dependency')
