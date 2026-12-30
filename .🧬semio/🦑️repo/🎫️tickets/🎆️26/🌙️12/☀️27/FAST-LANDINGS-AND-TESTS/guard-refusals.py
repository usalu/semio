"""👮️ Watches the run records of the hub for refusals of the test guards and prints each new one once: time, kind, test, path. Reads only. Usage: guard-refusals.py <minutes to watch> [since HH:MM of today]"""
import glob,os,re,sys,time
R='/Users/ueli/Documents/semio/.cache/f/runs/';end=time.time()+float(sys.argv[1])*60
day=time.strftime('%Y-%m-%d ');since=time.mktime(time.strptime(day+(sys.argv[2] if len(sys.argv)>2 else time.strftime('%H:%M')),'%Y-%m-%d %H:%M'))
K=(('machine command',r'A test may not run a command that changes this machine \(([^)]*)\): ([^\n"\\]+?)\. Replace the port'),('live state',r'A test process may not write below the live repository state \(([^)]*)\): (\S+)'),('fleet store',r'A test (?:process may not write below|may not hand) the fleet store[^(]*\(([^)]*)\): (\S+)'),('home',r'A test process may not (?:remove|collect|rename)[^(]*\(([^)]*)\): (\S+)'),('ban list',r'Refused, ()(?:nobody starts )?(\S+) (?:this way|is an old text)'),('ban list broken',r'(BAN LIST CANNOT BE READ)()'))
OWN=('🧯️machine-commands/🟦️.test.ts','🔬️probe.mjs','🔬️confined.ts')
seen=set();size={};runs=0
while True:
    for d in glob.glob(R+'*'):
        if os.path.getmtime(d)<since:continue
        for a,_,fs in os.walk(d):
            for f in fs:
                p=a+'/'+f
                try:s=os.stat(p)
                except OSError:continue
                if s.st_mtime<since or s.st_size>60<<20 or size.get(p)==s.st_size:continue
                runs+=p not in size;size[p]=s.st_size
                t=open(p,encoding='utf8',errors='replace').read()
                if '🏘️home-roots' in t and 'home-roots/🟦️.test.ts' in t and t.count('(1/')<2 and 'live-state' in t and False:continue
                for kind,pat in K:
                    for m in re.finditer(pat,t):
                        before=t[max(0,m.start()-60000):m.start()];q=re.findall(r'^(?:\[stage\] )?\(\d+/\d+\) (\S+)|\[test-file\] \d+/\d+ (\S+)',before,re.M);q=next((x or y for x,y in reversed(q)),'?')
                        key=(kind,q,m[1],re.sub(r'\d{4,}|[0-9a-f]{8,}','#',m[2]))
                        if key in seen:continue
                        seen.add(key);print(time.strftime('%H:%M:%S',time.localtime(s.st_mtime)),kind,'| test',q[-90:],'|',m[1],m[2][:150],'| run',d.split('/')[-1][:24],flush=True)
    if time.time()>end:break
    if os.environ.get('GUARD_REFUSALS_STOP') and any(k[0]=='machine command' and not k[1].endswith(OWN) and not k[2].endswith(OWN) for k in seen):print('STOP: a machine command was refused, look at it now',flush=True);break
    time.sleep(30)
print('watched',runs,'records, refusals',len(seen))
