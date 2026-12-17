import json, os, runpy, subprocess, sys
from pathlib import Path
here=Path(__file__).parent
link_tests="--link-tests" in sys.argv[1:]
build=here/'🗑️generated/coverage-native-target/b/debug/build'
root=build/'semio-os-store-document/3f4f022a23960242/fingerprint/lib-semio_os_store_document'
index={}
for path in build.glob('*/*/fingerprint/lib-*'):
    if path.suffix or path.stat().st_size != 16: continue
    try: index[int.from_bytes(bytes.fromhex(path.read_text().strip()),'little')]=path
    except (ValueError,OSError): continue
find=lambda path,name: next(index[fingerprint] for _,dep,_,fingerprint in json.loads(path.with_suffix('.json').read_text())['deps'] if dep==name)
value=find(root,'semio_framework_value')
serde=find(value,'serde_json')
outputs=list((serde.parent.parent/'out').glob("*serde_json-*.rmeta"))
assert len(outputs)==1,outputs
original=subprocess.run
def run(args,**kwargs):
    if args[0]=='rustc':
        args=args+['--extern',f'serde_json={outputs[0]}']
        if link_tests:
            library=outputs[0].with_suffix(".rlib")
            assert library.is_file(),library
            args+=['--extern',f'serde_json={library}']
    return original(args,**kwargs)
subprocess.run=run
sys.argv=['check-cached-native.py','semio-os-store-document','🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/🦀️.rs','🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📦️packages/🦀️rust/Cargo.toml','--snapshot','3f4f022a23960242','--link-tests' if link_tests else '--tests']
runpy.run_path(str(here/'check-cached-native.py'),run_name='__main__')
