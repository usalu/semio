"""🧺️ The answers of the workers to collect requests of the hub, newest per machine. Reads only. Usage: collect-answers.py <minutes>"""
import json,os,glob,sys,time
S='/Users/Shared/semio-store/v1/origins/';G=2**30
for m in sorted(os.listdir(S)):
    for p in glob.glob(S+m+'/collect-result-*.json'):
        if time.time()-os.stat(p).st_mtime>60*float(sys.argv[1]):continue
        d=json.load(open(p));d=d.get('result',d)
        if d.get('requester')!='g1-server':continue
        print('==',m,d['state'],json.dumps(d.get('progress')),d.get('refusal') or '')
        for c in d['classes']:print('  ',c['class'],c['state'],round(c['bytes']/G,2),'GiB; kept',[(k['reason'],k['count'],round(k['bytes']/G,2)) for k in c['kept'][:5]],str(c.get('refusal') or '')[:200])
