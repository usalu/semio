import json,subprocess,re,sys,os
files=json.load(open('/private/tmp/claude-501/s/410251243752/scratchpad/suites.json'))
B='/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun'
os.chdir('/private/tmp/h1'); log=open('/private/tmp/claude-501/s/410251243752/scratchpad/bun.log','w')
for f in files:
    if '"bun:test"' not in open(f,encoding='utf-8').read(): continue
    try: r=subprocess.run([B,'test','./'+f],capture_output=True,text=True,timeout=120); o=r.stdout+r.stderr; rc=r.returncode
    except subprocess.TimeoutExpired: o='TIMEOUT'; rc=124
    log.write(f'=== {rc} {f}\n{o}\n'); log.flush()
    s=re.findall(r'^\s*(\d+) (pass|fail|skip)',o,re.M)
    print(rc,dict((k,int(v)) for v,k in s),f.split('elements/')[-1][-75:],flush=True)
