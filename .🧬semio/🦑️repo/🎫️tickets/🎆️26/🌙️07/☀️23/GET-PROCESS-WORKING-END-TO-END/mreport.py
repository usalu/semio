import json,sys,re
r=json.load(open('🗑️generated/m-machines-all-report.json'))
rows=[];ok=0
for s in r['stepResults']:
    res=s['result'];bad=res.startswith('[exception]') or res.startswith('[timeout]')
    ok+=not bad
    short=re.sub(r'\s+',' ',res)[:230].replace('|','/')
    name=s['name'].replace('|','/')
    rows.append("| %s | %s | %s |"%(name[:12].split(' ')[0],name,("FAIL: " if bad else "pass: ")+short))
print("\n".join(rows))
print("\npassed %d of %d; run.passed=%s"%(ok,len(r['stepResults']),r['run']['passed']))
