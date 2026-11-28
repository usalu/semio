import json,sys
r=json.load(open('🗑️generated/%s-report.json'%sys.argv[1]))
ok=0
for s in r['stepResults']:
    bad=s['result'].startswith('[exception]') or s['result'].startswith('[timeout]')
    ok+= not bad
    print(('FAIL ' if bad else 'ok   ')+s['name'][:90],'=>',s['result'][:int(sys.argv[2]) if len(sys.argv)>2 else 300].replace('\n','|'))
print(ok,len(r['stepResults']),r['run']['passed'])
