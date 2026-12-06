import json
W='/Users/ueli/semio-wave-sp/1205/TU1/w/'
F='🧰️framework/🔨️modules/🏃️process/📦️artifacts/🕸️wasm-build/🧪️tests/🧫️fixtures/source-boundary.json'
import os,shutil
os.makedirs(os.path.dirname(W+F),exist_ok=True)
t=open('/Users/ueli/Documents/semio/'+F,encoding='utf8').read()
t=t.replace('{"id":"unit-test-allowance","valid":true,','{"id":"unit-library-allowance","valid":true,')
t=t.replace('"kind":"test"','"kind":"library"')
t=t.replace('    {"id":"unknown-kind"','    {"id":"test-unit-has-no-row-of-its-own","valid":false,"unit":{"manifest":"history/Cargo.toml","packageName":"semio-os-history","target":"semio_os_history","kind":"test","maxSourceBytes":270336,"maxSourceFiles":32,"maxActiveLines":4096}},\n    {"id":"unknown-kind"')
json.loads(t)
open(W+F,'w',encoding='utf8').write(t)
print(t.count('library'))
