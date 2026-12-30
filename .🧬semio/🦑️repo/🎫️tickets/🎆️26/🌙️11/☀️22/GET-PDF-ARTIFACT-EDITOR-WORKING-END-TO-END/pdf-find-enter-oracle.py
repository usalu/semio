import json, sys
cases=json.load(sys.stdin)['cases']
print(json.dumps([('previous' if x['shift'] else 'next') if all((x['enter'],not x['ctrl'],not x['meta'],not x['alt'],not x['composing'],x['bound'],x['enabled'])) else None for x in cases]))
