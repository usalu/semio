"""🧬️ Runs import-phase.ts on live's text and asks macOS every 20 s what kinds of memory the process holds (`footprint`, and `vmmap -summary` when a new highest value is reached), so that memory the engine keeps free can be told from memory held outside it. Looks only at the process it started. usage, from the checkout root: memory-kinds.py <output folder> [forced]   (`forced`: import-phase collects and releases before every step, GCSTEPS=1)"""
import glob,os,re,subprocess,sys,time
D=os.path.dirname(os.path.abspath(__file__));out=sys.argv[1];os.makedirs(out,exist_ok=True);b=glob.glob(os.path.expanduser('~/Library/Caches/semio/runtimes/bun/90987a3a*/bun'))[0]
env={**os.environ,'BUN_RUNTIME_TRANSPILER_CACHE_PATH':'0','HEAP':out+'/heap.jsonl'}
if 'forced' in sys.argv:env['GCSTEPS']='1'
t=time.time();c=subprocess.Popen([b,D+'/import-phase.ts','live'],env=env,stdout=open(out+'/run.txt','w'),stderr=subprocess.STDOUT);most=0
while c.poll() is None and time.time()-t<1200:
    f=subprocess.run(['footprint','-p',str(c.pid)],capture_output=True,text=True).stdout;m=re.search(r'Footprint: *([\d.]+) *(KB|MB|GB)',f)
    if m:
        mb=float(m[1])*{'KB':1/1024,'MB':1,'GB':1024}[m[2]]
        with open(out+'/footprint.txt','a') as h:h.write(f'\n== {time.time()-t:.0f} s {mb:.0f} MB\n'+'\n'.join(f.splitlines()[:26])+'\n')
        if mb>most*1.05:
            most=mb;v=subprocess.run(['vmmap','-summary',str(c.pid)],capture_output=True,text=True).stdout
            open(out+'/vmmap-highest.txt','w').write(f'{time.time()-t:.0f} s {mb:.0f} MB\n'+v)
    time.sleep(20)
print('exit',c.poll(),f'{time.time()-t:.0f} s, highest {most:.0f} MB')
