"""🧩️ Do the files of a stage survive arriving one at a time and in any order? Lays each changed, new and deleted file of a stage ALONE over a private copy of live, then all together, and bundles the entry programs each time (an import without its file or its name is an error; nothing is run). Live is only read.
usage: python3 -I arrives-in-any-order.py <stage>... [--beside <stage>]   stages by name below ~/.local/share/semio; several are judged one by one, --beside lays another stage under them
       python3 -I arrives-in-any-order.py --test                          its own test: three made-up stages, two of which must be caught
exit 0: any order is safe; 1: some order is not, each with the file and the reason; 2: live itself does not bundle"""
import glob,json,os,re,shutil,subprocess,sys,tempfile
L="/Users/ueli/Documents/semio/";G=os.path.expanduser("~/.local/share/semio/");BUN=sorted(glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun")))[0]
P="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/";H="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/"
ENTRIES=[x for x in(P+"🏛️sealed/🚦️trampoline/🟦️.ts",P+"🏛️sealed/🚦️trampoline/🌡️background/🟦️.ts",P+"🌐️remote-execution/🛰️sidecar/🟦️.ts",P+"🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts",P+"🌐️remote-execution/🛰️sidecar/👷️agent/🟦️.ts",P+"🌡️host-capacity/🟦️.ts",P+"⌨️command/📦️dependencies/🟦️.ts",H+"🛡️warden/⌨️main/🟦️.ts",H+"🎫️gate/🟦️.ts") if os.path.isfile(L+x)]
CODE=(".ts",".mjs",".js",".tsx");block=re.compile(r"/\*.*?\*/",re.S);line=re.compile(r"(^|\s)//[^\n]*");spec=re.compile(r'''(?:from\s*|import\s*\(?\s*|new URL\(\s*)["'](\.[^"']+)["']''')
def read(stage):
    d=json.load(open(G+stage+"/stage.json",encoding="utf8"));dels=set(d.get("deletes") or [])
    return {f:None if f in dels else open(G+stage+"/tree/"+f,"rb").read() for f in{*d["bases"],*dels}}
def closure(entries,stages):
    seen=set();todo=list(entries)
    while todo:
        f=todo.pop()
        if f in seen:continue
        seen.add(f);texts=[s[f] for s in stages if s.get(f)]
        if os.path.isfile(L+f):texts.append(open(L+f,"rb").read())
        if f.endswith(CODE):
            for t in texts:
                for m in spec.finditer(line.sub(" ",block.sub("",t.decode("utf8","replace")))):todo.append(os.path.normpath(os.path.join(os.path.dirname(f),m.group(1))))
    return {f for f in seen if os.path.isfile(L+f)}
class Copy:
    def __init__(s,entries,stages):
        s.entries=entries;s.touched={f for x in stages for f in x};s.M=tempfile.mkdtemp(prefix="any-order-",dir=G+"bounded-mirrors")+"/";s.files=closure([*entries,*s.touched],stages)
        for f in s.files:os.makedirs(os.path.dirname(s.M+f),exist_ok=True);shutil.copyfile(L+f,s.M+f)
        for n in("package.json","tsconfig.json"):shutil.copyfile(L+n,s.M+n)
        os.symlink(L+"node_modules",s.M+"node_modules")
    def lay(s,now):
        for f in s.touched:
            at=s.M+f;want=now[f] if f in now else open(L+f,"rb").read() if os.path.isfile(L+f) else None
            if want is None:
                if os.path.lexists(at):os.unlink(at)
            else:os.makedirs(os.path.dirname(at),exist_ok=True);open(at,"wb").write(want)
    def faults(s):
        bad=[]
        for e in s.entries:
            o=tempfile.mkdtemp();r=subprocess.run(["nice","-n","19",BUN,"build","./"+e,"--target=bun","--outdir",o],cwd=s.M,capture_output=True,text=True,errors="replace",timeout=300);shutil.rmtree(o)
            if r.returncode:bad.append((e,next((x.strip() for x in(r.stdout+r.stderr).splitlines() if "error" in x.lower()),"?")))
        return bad
    def end(s):
        assert s.M.startswith(G+"bounded-mirrors/any-order-");shutil.rmtree(s.M)
def judge(stage,entries,under=None,say=print):
    under=under or {};c=Copy(entries,[stage,under]);unsafe=0
    try:
        c.lay(under);b=c.faults()
        if b:say("LIVE ITSELF DOES NOT BUNDLE:",b[0][0],b[0][1][:200]);return 2
        steps=[({f:t},("deleted " if t is None else "")+f) for f,t in sorted(stage.items()) if "🧪️tests" not in f]+[(dict(stage),"the whole stage")]
        for now,name in steps:
            c.lay({**under,**now});b=c.faults()
            if b:unsafe+=1;say("  UNSAFE",name,"->",len(b),"of",len(entries),"programs, first:",b[0][0][-60:],"|",b[0][1][:220])
        say("  ",len(steps)-1,"files alone and the whole stage:",f"{unsafe} unsafe" if unsafe else "any order is safe")
        return 1 if unsafe else 0
    finally:c.end()
def test():
    a=H+"🙋️asks/🟦️.ts";t=open(L+a,"rb").read();new=H+"🙋️asks/made-up.ts";old=H+"🙋️asks/🧬️schema/🔣️.json";e=[a];quiet=lambda *x:print("     ",*[str(y)[-150:] for y in x])
    cases=[("a harmless comment",{a:t+b"\n/** harmless */\n"},0),("a changed file that needs a new one of the same stage",{a:b'import{madeUpV1}from"./made-up.ts";void madeUpV1;\n'+t,new:b"export const madeUpV1=1;\n"},1),("a file deleted that the old text still needs, the case of 2 January",{a:t.replace(b'import schema from"./\xf0\x9f\xa7\xac',b'const schema={definitions:{Policy:{const:{directory:"a",heartbeatMilliseconds:1,missedBeats:1,maximumFileBytes:1}}}};//').split(b"\n",0)[0],old:None},1)]
    good=True
    for name,stage,want in cases:
        got=judge(stage,e,say=quiet);good&=got==want;print("ok  " if got==want else "FAIL",name,"wanted",want,"got",got)
    left=glob.glob(G+"bounded-mirrors/any-order-*");print("copies left behind",len(left));return 0 if good and not left else 1
if __name__=="__main__":
    a=sys.argv[1:]
    if a==["--test"]:sys.exit(test())
    under={};
    if "--beside" in a:i=a.index("--beside");under=read(a[i+1]);del a[i:i+2]
    if not a:sys.exit(__doc__)
    worst=0
    for s in a:print("##",s,flush=True);worst=max(worst,judge(read(s),ENTRIES,under,lambda *x:print(*x,flush=True)))
    sys.exit(worst)
