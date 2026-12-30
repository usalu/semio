"""🔄️ Follows the published version of every graph service (`services` of sidecar-code.json) and ends when one runs the set it was seen waiting for. Says every change once. Reads only the store. Usage: watch-service-renewal.py [hours]"""
import glob,json,sys,time
end=time.time()+3600*float(sys.argv[1] if len(sys.argv)>1 else 10);old={};T=lambda ms:time.strftime('%d %H:%M:%S',time.localtime(ms/1000))
while time.time()<end:
    for f in glob.glob('/Users/Shared/semio-store/v1/origins/g1-*/sidecar-code.json'):
        o=f.split('/')[-2]
        try:r=json.load(open(f)).get('services',{}).get('graph-service')
        except (OSError,ValueError):continue
        if r is None:continue
        k=(r['pid'],r['running'],r['disk'],r.get('waiting'));b=old.get(o)
        if b is not None and b['key']==k:continue
        print(time.strftime('%H:%M:%S'),o,'pid',r['pid'],'since',T(r['startedMs']),'runs',r['running'],'should run',r['disk'],r.get('waiting',''),flush=True)
        if b is not None and b['wanted'] and r['pid']!=b['key'][0] and r['running'] in b['wanted']:
            print('RENEWED',o,'from',b['key'][1],'to',r['running'],'| was behind since',T(b['since']) if b['since'] else '?','| said last:',b['key'][3] or 'nothing in the way',flush=True);raise SystemExit
        wanted=(b['wanted'] if b and b['key'][0]==r['pid'] else set())|({r['disk']} if r['disk']!=r['running'] else set());old[o]={'key':k,'wanted':wanted,'since':r.get('staleSinceMs')}
    time.sleep(15)
print('no renewal seen; services with a version:',sorted(old))
