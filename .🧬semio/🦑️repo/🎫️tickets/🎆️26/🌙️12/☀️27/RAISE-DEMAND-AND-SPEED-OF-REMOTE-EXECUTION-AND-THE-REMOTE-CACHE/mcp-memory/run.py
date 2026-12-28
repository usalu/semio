import json,os,subprocess,sys,threading,time,re,glob,signal
root="/Users/ueli/Documents/semio";W=os.path.dirname(os.path.abspath(__file__));bun=glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun"))[0]
args=[a for a in json.load(open(root+"/.mcp.json"))["mcpServers"]["semio"]["args"]];i=args.index("--catalog-target");del args[i:i+2]
i=args.index("--catalog");del args[i:i+2]
env=dict(os.environ,SEMIO_OS_MCP_BIN=W+"/stub",SEMIO_LANGUAGE="en")
err=open(W+"/err.log","w");p=subprocess.Popen(["nice",bun,"--preload",W+"/probe.ts",root+"/📜️script.ts",*args],cwd=root,env=env,stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=err)
out=[];threading.Thread(target=lambda:[out.append(l) for l in p.stdout],daemon=True).start()
def fp(pid):
    o=subprocess.run(["/usr/bin/footprint","--noCategories","-p",str(pid)],capture_output=True,text=True).stdout;m=re.search(r"Footprint:\s*([\d.]+) (\w+)",o);return m and m[1]+" "+m[2]
send=lambda d:(p.stdin.write((json.dumps({"jsonrpc":"2.0",**d})+"\n").encode()),p.stdin.flush())
try:
    send({"id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"m","version":"0"}}});send({"method":"notifications/initialized"});send({"id":2,"method":"tools/list"})
    for t in (3,8,15,25):
        time.sleep(t-(getattr(fp,"t",0)));fp.t=t;print(t,"s footprint",fp(p.pid),"alive",p.poll() is None,"answers",len(out),flush=True)
        if p.poll() is not None: break
    if p.poll() is None:
        p.send_signal(signal.SIGUSR2);time.sleep(4);print("after gc footprint",fp(p.pid));time.sleep(6);print("later",fp(p.pid))
finally:
    try:p.stdin.close();p.wait(10)
    except Exception: p.terminate();p.wait(10)
print("exit",p.returncode)
