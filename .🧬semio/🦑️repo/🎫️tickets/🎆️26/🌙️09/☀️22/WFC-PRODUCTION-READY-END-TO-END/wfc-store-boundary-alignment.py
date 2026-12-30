import json,tomllib,sys
from pathlib import Path
p=Path(sys.argv[1])
policy=json.loads((p/'🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🔣️policy.json').read_text())['storage']['sourceBoundary']
names=('semio-os-store-engine','semio-os-store-one-item-publication')
for row in policy['unitLimits']:
 if row['packageName'] not in names: continue
 meta=tomllib.loads((p/row['manifest']).read_text())['package']
 local=meta['metadata']['semio']['rust-source-boundary']
 expected={k:row[k] for k in ('maxSourceBytes','maxSourceFiles','maxActiveLines')}
 assert meta['name']==row['packageName'] and row['kind']=='library'
 assert local==expected,(row['packageName'],local,expected)
 print(row['packageName'],expected)
