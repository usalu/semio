import json,os,subprocess,re,sys,time
S='/private/tmp/claude-501/s/630522798485/scratchpad';C=S+'/slot'
sel=json.load(open(S+'/slotsel.json'));out=open(S+f'/res-{sys.argv[1]}.jsonl','a')
done={json.loads(l)['f'] for l in open(S+f'/res-{sys.argv[1]}.jsonl')}
env={**os.environ,'SEMIO_LANGUAGE':''};env.pop('SEMIO_LANGUAGE')
for f in sel:
    if f in done: continue
    if not os.path.exists(os.path.join(C,f)): r={'f':f,'r':'absent'}
    else:
        t=time.time()
        p=subprocess.Popen(['bun','test','./'+f],cwd=C,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,start_new_session=True,env=env)
        try:o=p.communicate(timeout=180)[0].decode(errors='replace')
        except subprocess.TimeoutExpired:
            os.killpg(p.pid,9);o=p.communicate()[0].decode(errors='replace')+'\nTIMEOUT180'
        m=lambda k:sum(int(x) for x in re.findall(r'^ *(\d+) '+k+'$',o,re.M))
        r={'f':f,'r':f"{m('pass')}/{m('fail')}"+(' timeout' if 'TIMEOUT180' in o else ''),'s':round(time.time()-t),'pkg':sorted(set(re.findall(r"Cannot find package '([^']+)'",o))),'mod':re.findall(r"Cannot find module '([^']+)'",o)[:2],'fails':re.findall(r'^\(fail\) (.*?)(?: \[[\d.]+ms\])?$',o,re.M)[:6]}
    out.write(json.dumps(r,ensure_ascii=False)+'\n');out.flush()
