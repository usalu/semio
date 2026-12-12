import json,subprocess,os,sys
R='/Users/ueli/Documents/semio'
G=os.path.join(os.path.dirname(os.path.abspath(__file__)),'🗑️generated')
d=json.load(open(os.path.join(G,'fleet-convergence-classify.json')))
out=[]
for r in d['rows']:
    if r['cls']!='c' or r['sub']!='differs':continue
    p=r['path'];local=os.path.join(R,p);blob=f"/Volumes/semio-store/v1/blobs/{r['store']['sha'][:2]}/{r['store']['sha']}"
    head=subprocess.run(['git','-C',R,'show','HEAD:'+p],capture_output=True)
    row={'path':p,'trackedAtHead':head.returncode==0,'diffstat':r.get('diffstat'),'storeOrigin':r['store']['origin'],'storeHlc':r['store']['hlc'],'storeBytes':r['store']['bytes'],'localBytes':r['local']['bytes'],'queued':bool(r.get('queued'))}
    if head.returncode==0:
        base=os.path.join(G,'merge-base.tmp');open(base,'wb').write(head.stdout)
        m=subprocess.run(['git','merge-file','-p','--',local,base,blob],capture_output=True)
        row['mergeVsHead']='clean' if m.returncode==0 else ('conflicts:%d'%m.returncode if m.returncode>0 else 'error')
        row['headEqualsStore']=head.stdout==open(blob,'rb').read()
        row['headEqualsLocal']=head.stdout==open(local,'rb').read()
    out.append(row)
json.dump(out,open(os.path.join(G,'merge-preview.json'),'w'),indent=1,ensure_ascii=False)
import collections
print(len(out),collections.Counter((x['trackedAtHead'],x.get('mergeVsHead')) for x in out))
print('headEqualsStore',sum(1 for x in out if x.get('headEqualsStore')),'headEqualsLocal',sum(1 for x in out if x.get('headEqualsLocal')))
