import json,subprocess,sys
R="/private/tmp/claude-501/s/488466868768/scratchpad/t/debug/repo"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/REPO-RUST-CONTROL-PLANE-END-TO-END/fleet-status-parity.ts"
def run(cmd):
    p=subprocess.run(cmd,capture_output=True,text=True,timeout=120); return p.stdout,p.stderr,p.returncode
def diff(a,b,path,out):
    if type(a)!=type(b): out.append((path,"type",str(a)[:80],str(b)[:80])); return
    if isinstance(a,dict):
        if list(a)!=list(b): out.append((path,"keys",list(a),list(b)))
        for k in a:
            if k in b: diff(a[k],b[k],path+"/"+k,out)
    elif isinstance(a,list):
        if len(a)!=len(b): out.append((path,"len",len(a),len(b)))
        for i,(x,y) in enumerate(zip(a,b)): diff(x,y,path+"/%d"%i,out)
    elif a!=b: out.append((path,"value",a,b))
for section in sys.argv[1:]:
    n=run([R,"fleet","status","--section="+section,"--json"]); t=run(["repo",T,"status","--section="+section,"--json"])
    try: a=json.loads(n[0]); b=json.loads(t[0])
    except Exception as e: print(section,"unparseable",e,n[1][:200],t[1][:200]); continue
    out=[]; diff(a["sections"].get(section),b["sections"].get(section),section,out)
    print("==",section,"native exit",n[2],"ts exit",t[2],"diffs",len(out)); 
    for o in out[:12]: print("  ",o)
