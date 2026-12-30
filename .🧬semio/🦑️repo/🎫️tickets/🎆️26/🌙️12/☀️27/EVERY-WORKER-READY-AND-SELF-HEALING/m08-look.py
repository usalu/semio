"""👀 One line: m08's attestation, stage, queues. Usage: m08-look.py"""
import json,time
D='/Users/Shared/semio-store/v1/origins/g1-m08/';a=json.load(open(D+'attest.json'));c=json.load(open(D+'activity.json'));q=a['queue']
print(time.strftime('%T'),'age',round(time.time()-a['wallMs']/1000),c.get('stage'),'files',a['files'],'of',a['expected'],{k:(len(v) if isinstance(v,list) else v) for k,v in q.items()},'extra keys',{k:a[k] for k in a if k not in('queue','failures','files','expected') and isinstance(a[k],(int,bool)) and k not in('version','wallMs')})
