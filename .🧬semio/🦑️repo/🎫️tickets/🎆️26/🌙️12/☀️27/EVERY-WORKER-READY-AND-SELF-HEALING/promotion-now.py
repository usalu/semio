"""🚦 Names, per worker, the last promotion failure and the serving state. Reads published records only."""
import json,os,time,sys
sys.path.insert(0,os.path.join(os.path.dirname(os.path.abspath(__file__)),'../FAST-LANDINGS-AND-TESTS'));import macs
S='/Users/Shared/semio-store/v1/origins/'
print(time.strftime('%H:%M:%S'))
for o in macs.asked():
    f='-';s='-'
    try:
        d=json.load(open(S+f'g1-{o}/promotion-failure.json'));f=time.strftime('%H:%M:%S',time.localtime(d['updatedMs']/1000))+' '+next((x.split('library/')[-1][:60] for x in d['lines'] if 'not promoted:' in x),'?')
    except FileNotFoundError: pass
    except Exception as e: f=type(e).__name__
    try: d=json.load(open(S+f'g1-{o}/serving.json'));s=json.dumps(d,ensure_ascii=False)[:230]
    except Exception as e: s=type(e).__name__
    print(o,'| FAIL',f,'|',s)
