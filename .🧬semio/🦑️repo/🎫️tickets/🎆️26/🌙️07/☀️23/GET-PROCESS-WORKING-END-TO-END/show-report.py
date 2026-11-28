import json,sys
r=json.load(open(sys.argv[1]))
print(r['run']['passed'],r['run']['failures'],r['run']['ranSteps'],'/',r['run']['expectedSteps'])
for s in r['stepResults']: print('-',s['name'],'=>',s['result'][:int(sys.argv[2]) if len(sys.argv)>2 else 500],s['newErrors'])
