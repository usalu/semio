from pathlib import Path
import json

ticket = Path(__file__).resolve().parent
root = ticket.parents[6]
subset = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any'
fixtures = subset / '🧪️tests/🧫️fixtures/🧬️mutations'
source = fixtures / '🏷️rename-product/✅apply'
target = fixtures / '🖼️set-product-type5-evidence/✅apply'
target.mkdir(parents=True, exist_ok=True)
load = lambda name: json.loads((source / f'🔣️.{name}.json').read_text(encoding='utf-8'))
write = lambda name, value: (target / f'🔣️.{name}.json').write_text(json.dumps(value, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
before = load('before')
before['catalogue']['products'][0]['type5'] = None
before['geometry']['objects']['geom.filter'] = {'id':'geom.filter', 'shape':None, 'symbolic':None, 'spaces':[], 'surfaces':[], 'ports':[], 'parameterBindings':{}}
after = json.loads(json.dumps(before))
evidence = {'geometryId':'geom.filter','recognition':None}
after['catalogue']['products'][0]['type5'] = evidence
diff = load('diff')
diff['products']['modified'][0]['patch'] = {'name':None, 'type5':{'value':evidence}, 'variantType5':[]}
write('before', before)
write('after', after)
write('mutation', {'SetProductType5Evidence':{'productId':'product.pr600', 'variantId':None, 'newEvidence':evidence}})
write('diff', diff)
write('outcome', {'status':'applied'})

path = subset / '🔮️oracles/🔣️.json'
oracle = json.loads(path.read_text(encoding='utf-8'))
for catalogue in oracle['mutationCatalogs']:
    vectors = catalogue['vectors']
    if any(v['mutationId'] == 'rename-product' for v in vectors) and not any(v['mutationId'] == 'set-product-type5-evidence' for v in vectors):
        index = next(i for i,v in enumerate(vectors) if v['mutationId'] == 'rename-product') + 1
        vectors.insert(index, {'mutationId':'set-product-type5-evidence', 'sourceMutationDirectoryName':'🖼️set-product-type5-evidence', 'mutationDirectoryName':'🖼️set-product-type5-evidence', 'scenarios':[{'id':'apply', 'directoryName':'✅apply'}]})
        break
path.write_text(json.dumps(oracle, ensure_ascii=False, indent=2) + '\n', encoding='utf-8')
