"""🧪 Independent recursive reference for bounded ordinary structure fixtures."""
import json
from pathlib import Path
case = json.loads((Path(__file__).parent / 'cases.json').read_text(encoding='utf-8'))
seen = set()
figures = []
def visit(value, owner=None, figure=None):
    for pos, item in enumerate(value if isinstance(value,list) else [value]):
        if isinstance(item,dict) and 'ref' in item:
            ref=item['ref']
            if ref in seen:
                continue
            seen.add(ref)
            owner_key=(ref,[])
            item=case['objects'].get(str(ref))
        else:
            owner_key=(owner[0],owner[1]+[pos]) if owner else None
        if isinstance(item,int):
            if figure is not None: figures[figure]['marked'].append(item)
        elif isinstance(item,dict):
            if item.get('type')=='MCR':
                if figure is not None and 'mcid' in item: figures[figure]['marked'].append(item['mcid'])
            elif item.get('type')!='OBJR' and item.get('s'):
                role=case['roles'].get(item['s'],item['s'])
                if role in ('Figure','Formula') and owner_key:
                    figures.append({'object':owner_key[0],'path':owner_key[1],'role':role,'marked':[]})
                    figure=len(figures)-1
                if 'k' in item: visit(item['k'],owner_key,figure)
visit(case['root'])
assert figures==case['expected'], figures
print('independent ordinary fixture:',json.dumps(figures))

for sample in case['bounds']:
    iterator = iter(range(sample['count']))
    consumed = sum(1 for _ in __import__('itertools').islice(iterator, sample['budget']))
    limited = next(iterator, None) is not None
    assert (consumed, limited) == (sample['visited'], sample['limited']), sample['name']
print('independent deep/wide boundary counts:', len(case['bounds']))
