import subprocess,sys,time,statistics,os,select
def run(cmd):
    t=time.monotonic()
    p=subprocess.Popen(cmd,stdout=subprocess.PIPE,stderr=subprocess.PIPE,cwd='/Users/ueli/Documents/semio')
    first=None; out=b''; open_=[p.stdout,p.stderr]
    while open_:
        for f in select.select(open_,[],[])[0]:
            b=os.read(f.fileno(),65536)
            if not b: open_.remove(f); continue
            if first is None: first=time.monotonic()-t
            if f is p.stdout: out+=b
    p.wait()
    return (time.monotonic()-t)*1000,(first or 0)*1000,p.returncode,out
new='/private/tmp/claude-501/s/021920679700/scratchpad/native-speed/debug/repo'
def bench(args,n=7):
    rows={'installed':[], 'new':[]}
    for i in range(n):
        for name,binary in (('installed','repo'),('new',new)):
            rows[name].append(run([binary]+args))
    for name,r in rows.items():
        print(f"{' '.join(args):38} {name:9} total median {statistics.median(x[0] for x in r):6.0f} ms (min {min(x[0] for x in r):.0f} max {max(x[0] for x in r):.0f})  first {statistics.median(x[1] for x in r):5.0f} ms  exit {r[-1][2]}")
    return rows
