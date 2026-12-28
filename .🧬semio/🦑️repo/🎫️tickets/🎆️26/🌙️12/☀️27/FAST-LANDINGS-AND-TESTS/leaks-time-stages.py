"""⏱️ Builds check-leaks-live-stage and check-leaks-b7-stage: the leak test's final-only case with 180 s instead of 20 s, to read how long it takes without and with b7. For checks only, never to land. Usage: python3 -I leaks-time-stages.py"""
import hashlib,json,os,shutil
S=os.path.expanduser('~/.local/share/semio/');R='/Users/ueli/Documents/semio/';p='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧪️tests/🕵️leaks/🟦️.ts'
def longer(t):
    a=t.index('test("final-only expensive component reports');b=t.index('\n},20000);',a);return t[:b]+'\n},180000);'+t[b+len('\n},20000);'):]
T=S+'check-leaks-b7-stage';assert not os.path.exists(T);shutil.copytree(S+'check-b7-without-closures-stage',T,copy_function=shutil.copy);f=T+'/tree/'+p;t=longer(open(f,encoding='utf8').read());open(f,'w',encoding='utf8').write(t)
d=json.load(open(T+'/stage.json'));d.update(id='check-leaks-b7-stage',title='CHECK ONLY, never to land: how long the leak test takes with b7');json.dump(d,open(T+'/stage.json','w'),ensure_ascii=False,indent=2)
T=S+'check-leaks-live-stage/';assert not os.path.exists(T);o=open(R+p,encoding='utf8').read();h=hashlib.sha256(o.encode()).hexdigest();os.makedirs(T+'base');os.makedirs(os.path.dirname(T+'tree/'+p));open(T+'base/'+h,'w',encoding='utf8').write(o);open(T+'tree/'+p,'w',encoding='utf8').write(longer(o))
json.dump({"version":1,"id":"check-leaks-live-stage","lane":"agent","title":"CHECK ONLY, never to land: how long the leak test takes without b7","after":[],"bases":{p:h},"deletes":[]},open(T+'stage.json','w'),ensure_ascii=False,indent=2);print('built')
