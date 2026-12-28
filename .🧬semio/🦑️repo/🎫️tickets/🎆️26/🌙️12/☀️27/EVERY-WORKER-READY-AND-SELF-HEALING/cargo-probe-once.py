"""Runs the Cargo probe once by hand, before it is landed: `python3 -I cargo-probe-once.py [<checkout-root>] [--dry-run]`. Prints one line per cheap check, then the compile of `semio-mcp-front-fake-backend` with a new `--cfg`, then the outcome a worker would publish. Differences to the worker: a detached cache image is not attached here (the check says so), no wait bounds apply (Ctrl-C ends it) and the fleet cache is only looked at when SEMIO_REMOTE_CACHE_ENDPOINT is set. Exit status: 0 passed, 1 failed, 2 unproven, 3 unanswered."""
import json,os,re,socket,subprocess,sys,threading,time,urllib.parse
PACKAGE,BINARY,CFG="semio-framework-repo-mcp-front","semio-mcp-front-fake-backend","semio_ready_probe"
MEMORY_EXIT=75
MEMORY=[r"signal: 9\b","SIGKILL","out of memory","Cannot allocate memory",r"memory allocation of \d+ bytes failed",r"exit code: 137\b","not enough memory","the slice load is not measured yet and the host capacity broker cannot fund it now",r"^\[capacity\] the .{1,80}? grant was (?:cancelled|preempted) after \d+ s ",r"^\[capacity\] die Zusage .{1,80}? wurde nach \d+ s (?:abgebrochen|verdrängt)"]
LINKER=["error: linking with ","error: linker ","linker `[^`]*` not found","undefined reference","Undefined symbols","cannot find -l","library not found for",r"error LNK\d{4}","collect2: error","^ld: "]
PROOF=[r"^error\[E\d{4}\]",r"due to \d+ previous errors?",r"^\s*--> \S+:\d+:\d+"]
def matches(lines,patterns): return any(re.search(p,re.sub("\x1b\\[[0-9;?]*[A-Za-z]","",line)) for line in lines for p in patterns)
def first_error(lines):
    for line in lines:
        if re.match(r"\s*error(\[\w+\])?:",line): return line.strip()
    return lines[-1].strip() if lines else None
def classify(check,exit,signal,lines):
    """What one ended command says, as the worker reads it (without its wait and work bounds)."""
    if exit==0 and signal is None: return {"outcome":"passed"}
    if signal is not None or exit==MEMORY_EXIT or matches(lines,MEMORY): return {"outcome":"unanswered","missing":"memory"}
    linker=check=="compile" and matches(lines,LINKER)
    proven=check=="toolchain" or linker or check=="compile" and matches(lines,PROOF)
    return {"outcome":"failed" if proven else "unproven","check":"linker" if linker else check,"cause":(first_error(lines) or "exit %s"%exit)[:300]}
def command(words,root,environment,echo):
    """Runs one command; answers exit status, signal, its error output lines and its standard output lines."""
    try: child=subprocess.Popen(words,cwd=root,env=environment,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True,errors="replace")
    except OSError as error: return 127,None,["error: %s"%error],[]
    errors,outputs=[],[]
    def drain(stream,into,show):
        for line in stream:
            into.append(line.rstrip("\n"))
            if show: print("    "+line.rstrip("\n"),flush=True)
    threads=[threading.Thread(target=drain,args=(child.stderr,errors,echo)),threading.Thread(target=drain,args=(child.stdout,outputs,False))]
    for thread in threads: thread.start()
    for thread in threads: thread.join()
    code=child.wait()
    return (None,-code,errors,outputs) if code<0 else (code,None,errors,outputs)
def partition(directory,inside,writable):
    """A cache partition as the worker's check reads it: present, mounted where the backend keeps an image, writable when asked."""
    point=os.path.join(directory,"m")
    if not os.path.isdir(point): return "no image is mounted at %s"%point
    if not os.path.exists(os.path.join(directory,"fixed.dir")) and os.stat(point).st_dev==os.stat(directory).st_dev: return "no image is mounted at %s (a worker would first try to attach it)"%point
    if writable:
        target=os.path.join(point,inside) if os.path.isdir(os.path.join(point,inside)) else point
        if not os.access(target,os.W_OK): return "%s is not writable"%target
    return None
def fleet(environment):
    endpoint=environment.get("SEMIO_REMOTE_CACHE_ENDPOINT")
    if not endpoint: return "not looked at (SEMIO_REMOTE_CACHE_ENDPOINT is not set)"
    url=urllib.parse.urlparse(endpoint)
    try:
        socket.create_connection((url.hostname,url.port or (443 if url.scheme.endswith("s") else 80)),timeout=3).close()
        return "answers: %s"%url.netloc
    except OSError as error: return "does not answer (noted only, withholds nothing): %s %s"%(url.netloc,error)
def environment_of(base):
    environment={key:value for key,value in base.items() if key not in ("SEMIO_HOST_CAPACITY_GRANT","SEMIO_HOST_CAPACITY_PLAN","SEMIO_BUILD_MODE")}
    environment.update(SEMIO_OFFLOAD="never",SEMIO_REMOTE_CACHE_UPLOAD="false",RUSTUP_AUTO_INSTALL="0",SEMIO_REPO_SELF_REINSTALL="off")
    return environment
def publish(answer):
    meaning={"passed":"cargo is offered","failed":"cargo is withheld","unproven":"the worker offers what it would without the probe","unanswered":"not probed yet: held stages offer what the cheap checks allow, a failing workspace stage keeps cargo withheld"}
    code="cargo-not-probed-"+answer["missing"] if answer["outcome"]=="unanswered" else "cargo-"+answer["outcome"]
    print("outcome: %s (%s)%s%s"%(answer["outcome"],code," check=%s"%answer["check"] if "check" in answer else ""," cause=%s"%answer["cause"] if "cause" in answer else ""))
    print("         "+meaning[answer["outcome"]])
    sys.exit({"passed":0,"failed":1,"unproven":2,"unanswered":3}[answer["outcome"]])
def main():
    words=[word for word in sys.argv[1:] if word!="--dry-run"]
    root=os.path.abspath(words[0] if words else os.getcwd())
    compile=["repo","cargo","--store=shared","--configuration=prototype","--","rustc","--offline","--locked","-p",PACKAGE,"--bin",BINARY,"--message-format=json-render-diagnostics","--","--cfg",'%s="%d"'%(CFG,time.time()*1000)]
    cheap=[("toolchain",["cargo","--version"]),("toolchain",["rustc","--version"]),("workspace",["cargo","metadata","--offline","--no-deps","--format-version","1"])]
    if "--dry-run" in sys.argv:
        for _,line in cheap: print(" ".join(line))
        print(" ".join(compile));return
    environment=environment_of(os.environ)
    for check,line in cheap:
        exit,signal,errors,outputs=command(line,root,environment,False)
        answer=classify(check,exit,signal,errors)
        print("check %-10s %-6s %s: %s"%(check,"ok" if answer["outcome"]=="passed" else "FAILED"," ".join(line[:2]),outputs[0][:80] if answer["outcome"]=="passed" and outputs and check=="toolchain" else "" if answer["outcome"]=="passed" else first_error(errors)),flush=True)
        if answer["outcome"]!="passed": publish(answer)
    for check,fault in (("mount",partition(os.path.join(root,".cache","b","d"),"bootstrap",False)),("unit-cache",partition(os.path.join(root,".cache","b","r"),"u",True))):
        print("check %-10s %-6s %s"%(check,"ok" if fault is None else "FAILED",fault or ""),flush=True)
        if fault is not None: publish({"outcome":"failed","check":check,"cause":fault})
    print("check %-10s %s"%("fleet",fleet(environment)))
    print("compile: "+" ".join(compile),flush=True)
    started=time.time();exit,signal,errors,outputs=command(compile,root,environment,True)
    print("compile ended: exit %s signal %s after %.0f s"%(exit,signal,time.time()-started))
    for line in outputs:
        try: message=json.loads(line)
        except ValueError: continue
        if message.get("reason")=="compiler-artifact" and (message.get("package_id","").find("repo/") >=0 or "mcp" in message.get("target",{}).get("name","")):
            print("artifact %s fresh=%s %s"%(message["target"]["name"],message.get("fresh"),message.get("executable") or " ".join(message.get("filenames",[]))))
    publish(classify("compile",exit,signal,errors))
if __name__=="__main__": main()
