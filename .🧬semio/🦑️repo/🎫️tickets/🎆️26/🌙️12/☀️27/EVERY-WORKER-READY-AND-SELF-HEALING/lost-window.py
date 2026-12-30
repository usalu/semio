"""🧳️ Lists what a machine keeps in its folder of set-aside texts, page by page, and names the entries whose stamp or whose writing time lies in a window. Read only. Usage: lost-window.py g1-m03 <fromMs> <toMs> <out.json> [sinceMs|0] [list|entries]"""
import collections,json,os,subprocess,sys,time
m,a,b,out=sys.argv[1],int(sys.argv[2]),int(sys.argv[3]),sys.argv[4];since=int(sys.argv[5]) if len(sys.argv)>5 else None;op=sys.argv[6] if len(sys.argv)>6 else 'list';os.environ['SEMIO_REPO_SELF_REINSTALL']='off';T=lambda ms:time.strftime('%d %b %H:%M:%S',time.localtime(ms/1000))
rows=[];cursor=None;pages=0
while True:
    q={'op':op,'limit':500,**({'sinceMs':since} if since else {}),**({'after':cursor} if cursor else {})}
    for attempt in range(3):
        o=subprocess.run(['repo','fleet','mesh','call',m,'lost','--json','--language=en','--input=-'],input=json.dumps(q),capture_output=True,text=True,errors='replace',cwd='/Users/ueli/Documents/semio',timeout=170)
        i=o.stdout.find('{"ok"')
        if i>=0:break
        print('no answer, try',attempt+1,o.stderr[-200:],flush=True);time.sleep(5)
    else:raise SystemExit('gave up')
    d=json.JSONDecoder().raw_decode(o.stdout[i:])[0]
    if not d.get('ok'):raise SystemExit(str(d)[:400])
    r=d['result'];rows+=r['rows'];pages+=1;print('page',pages,'rows',len(rows),'next',str(r.get('next'))[:60],flush=True)
    n=r.get('next')
    if not n or n==cursor:break
    cursor=n
    json.dump(rows,open(out,'w'),ensure_ascii=False)
json.dump(rows,open(out,'w'),ensure_ascii=False)
S=[x for x in rows if a<=(x.get('eventMs') or 0)<=b];W=[x for x in rows if a<=(x.get('writtenMs') or 0)<=b]
print('all',len(rows),'| stamp in the window',len(S),'| written in the window',len(W),'| reasons',collections.Counter(x.get('reason') for x in rows).most_common(4));print('oldest stamp',T(min(x['eventMs'] for x in rows)),'oldest written',T(min(x['writtenMs'] for x in rows)))
h=collections.Counter(time.strftime('%d %b %Hh',time.localtime(x['writtenMs']/1000)) for x in rows);print('written per hour',sorted(h.items())[:40])
