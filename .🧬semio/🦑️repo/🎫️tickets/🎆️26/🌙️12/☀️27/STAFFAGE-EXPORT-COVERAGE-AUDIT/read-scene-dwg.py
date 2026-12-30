import json, subprocess, sys
reader = '🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🐍️oracles/📐️dwg.py'
python = '/Users/ueli/Library/Caches/semio/staffage-oracles/dwg/bin/python'
d = json.loads(subprocess.check_output([python, '-I', reader, sys.argv[1]]))
xs = [x for entity in d['entities'] for x, _ in entity.get('points', [])]
assert d['version'] == 'AC1024' and d['insunits'] == 6
assert d['totalEntities'] > 0 and sum(x < 2.4 for x in xs) > 0 and sum(x > 2.8 for x in xs) > 0
print(json.dumps({'version': d['version'], 'units': d['units'], 'entities': d['totalEntities'], 'layers': list(d['layers']), 'leftPoints': sum(x < 2.4 for x in xs), 'rightPoints': sum(x > 2.8 for x in xs), 'extents': [d['extmin'], d['extmax']]}))
