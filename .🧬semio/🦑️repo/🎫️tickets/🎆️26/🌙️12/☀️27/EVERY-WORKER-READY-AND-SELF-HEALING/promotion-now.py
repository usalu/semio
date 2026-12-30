"""🚦 Names, per worker, the last promotion failure and the serving state. Reads published records only."""
import json,os,time
S='/Users/Shared/semio-store/v1/origins/'
print(time.strftime('%H:%M:%S'))
for o in ['m02','m03','m06','m07','m08','m10','m11','m14','m15','m16','m17','m18','m20','m21','m22']:
    f='-';s='-'
    try:
        d=json.load(open(S+f'g1-{o}/promotion-failure.json'));f=time.strftime('%H:%M:%S',time.localtime(d['updatedMs']/1000))+' '+next((x.split('library/')[-1][:60] for x in d['lines'] if 'not promoted:' in x),'?')
    except FileNotFoundError: pass
    except Exception as e: f=type(e).__name__
    try: d=json.load(open(S+f'g1-{o}/serving.json'));s=json.dumps(d,ensure_ascii=False)[:230]
    except Exception as e: s=type(e).__name__
    print(o,'| FAIL',f,'|',s)
