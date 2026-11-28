import json,sys
r=json.load(open('🗑️generated/h-historyedit-report.json'))
print(r['run'].get('failures'))
for s in r['stepResults']: print(s['name'][:60],'|',str(s['result'])[:int(sys.argv[1]) if len(sys.argv)>1 else 400]);
