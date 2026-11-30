"""H175: proof overlay of staged trees inside the ticket folder so an idle fleet worker runs the staged files through the real runner. Like H173's, plus: every `join(import.meta.dir, "lit"...)` of a copied file is resolved against the ORIGINAL location and answers the copy when that file is part of the overlay (staged python oracles, the staged launcher module) and the live file otherwise; a bare `import.meta.dir/dirname/url` answers the original location. Usage: python3 make-proof.py <name> <stage-tree-dir>... [--also <live file>...]; prints the proof test files."""
import os,re,shutil,sys,json
ROOT="/Users/ueli/Documents/semio"
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"
name=sys.argv[1];args=sys.argv[2:]
also=[];trees=[];mode=trees
for a in args:
    if a=="--also": mode=also; continue
    mode.append(a)
OUT=os.path.join(ROOT,T,"🧰️scripts/H305/proof",name)
shutil.rmtree(OUT,ignore_errors=True);os.makedirs(OUT)
members={};origin={}
for tree in trees:
    for d,_,fs in os.walk(tree):
        for f in fs:
            rel=os.path.relpath(os.path.join(d,f),tree);members[rel]=os.path.join(d,f)
for rel in also: members.setdefault(rel,os.path.join(ROOT,rel))
where={}
for i,rel in enumerate(sorted(members)):
    ext=os.path.splitext(rel)[1]
    if "🧪️tests/" in rel and rel.endswith(".ts") and (os.path.basename(rel)=="🟦️.ts" or rel.endswith(".test.ts")):
        folder=os.path.join(OUT,"t%d"%i);os.makedirs(folder);where[rel]=os.path.join(folder,"test.ts")
    else: where[rel]=os.path.join(OUT,"m%d%s"%(i,ext))
spec=re.compile(r'''((?:from|import|require)\s*\(?\s*["'])(\.{1,2}/[^"']+)(["'])''')
joiner=re.compile(r'(?:join|resolve)\(\s*import\.meta\.dir(?:name)?((?:\s*,\s*"[^"]*")*)\s*\)')
urler=re.compile(r'new URL\(\s*"([^"]*)"\s*,\s*import\.meta\.url\s*\)')

def code_mask(text):
    """True for every character that is code (not inside a string, template text or comment); template substitutions are code."""
    n=len(text);mask=bytearray(n);i=0;stack=[];state="code"
    while i<n:
        c=text[i];two=text[i:i+2]
        if state=="code":
            if c=="'" : state="sq"
            elif c=='"': state="dq"
            elif c=="`": state="tpl"
            elif two=="//": state="line"
            elif two=="/*": state="block"
            elif c=="/" and re.search(r"(?:^|[(,=:\[!&|?{};])\s*$",text[max(0,i-40):i].split("\n")[-1]): state="rx"
            elif c=="{" and stack: stack[-1]+=1;mask[i]=1
            elif c=="}" and stack:
                if stack[-1]==0: stack.pop();state="tpl"
                else: stack[-1]-=1;mask[i]=1
            else: mask[i]=1
            if state!="code" and c in "'\"`": pass
        elif state in("sq","dq"):
            if c=="\\": i+=1
            elif (state=="sq" and c=="'") or (state=="dq" and c=='"'): state="code"
            elif c=="\n": state="code"
        elif state=="tpl":
            if c=="\\": i+=1
            elif c=="`": state="code"
            elif two=="${": stack.append(0);state="code";i+=1
        elif state=="rx":
            if c=="\\": i+=1
            elif c=="[": state="rxc"
            elif c=="/": state="code"
            elif c=="\n": state="code"
        elif state=="rxc":
            if c=="\\": i+=1
            elif c=="]": state="rx"
        elif state=="line":
            if c=="\n": state="code"
        elif state=="block":
            if two=="*/": state="code";i+=1
        i+=1
    if state!="code" or stack: raise SystemExit("scanner ended in state %s"%state)
    return mask
def sub_code(pattern,fn,text):
    mask=code_mask(text)
    return pattern.sub(lambda m: fn(m) if mask[m.start()] else m.group(0),text)
tests=[]
def mapped(path):
    rel=os.path.relpath(path,ROOT);return where.get(rel,path)
for rel,dest in where.items():
    orig=os.path.join(ROOT,rel);base=os.path.dirname(orig)
    if not rel.endswith((".ts",".mjs",".js")):
        os.makedirs(os.path.dirname(dest),exist_ok=True);shutil.copy(members[rel],dest);continue
    text=open(members[rel],encoding="utf8").read()
    def sub(m):
        target=os.path.normpath(os.path.join(base,m.group(2)));final=mapped(target)
        r=os.path.relpath(final,os.path.dirname(dest));return m.group(1)+(r if r.startswith(".") else "./"+r)+m.group(3)
    text=sub_code(spec,sub,text)
    def jsub(m):
        parts=re.findall(r'"([^"]*)"',m.group(1));return json.dumps(mapped(os.path.normpath(os.path.join(base,*parts))),ensure_ascii=False)
    text=sub_code(joiner,jsub,text)
    def usub(m):
        return "new URL(%s)"%json.dumps("file://"+mapped(os.path.normpath(os.path.join(base,m.group(1)))),ensure_ascii=False)
    text=sub_code(urler,usub,text)
    text=sub_code(re.compile(r'import\.meta\.dir(?:name)?'),lambda m:json.dumps(base,ensure_ascii=False),text)
    text=sub_code(re.compile(r'import\.meta\.url'),lambda m:json.dumps("file://"+orig,ensure_ascii=False),text)
    os.makedirs(os.path.dirname(dest),exist_ok=True)
    open(dest,"w",encoding="utf8").write(text)
    if "🧪️tests/" in rel and rel.endswith(".ts") and os.path.basename(dest)=="test.ts": tests.append(os.path.relpath(dest,ROOT))
for t in tests: print(t)
for rel,dest in where.items():
    if dest.endswith("test.ts"): print(os.path.basename(os.path.dirname(dest)),rel.split("🏗️build/")[-1],file=sys.stderr)
syn=os.path.join(OUT,"syn");os.makedirs(syn,exist_ok=True)
open(os.path.join(syn,"test.ts"),"w",encoding="utf8").write('''import {expect,test} from "bun:test";
import {readdirSync,readFileSync,statSync} from "node:fs";
import {join,dirname} from "node:path";
const root=join(dirname(import.meta.path),"..");
const files:string[]=[];
const walk=(dir:string)=>{for(const name of readdirSync(dir)){const path=join(dir,name);if(statSync(path).isDirectory()){if(name!=="syn")walk(path);}else files.push(path);}};
walk(root);
test("every file of the overlay parses: ts with the bun transpiler, json as json, py with python ast",()=>{
 const bad:string[]=[],skipped:string[]=[];let checked=0;const transpiler=new Bun.Transpiler({loader:"ts"});
 for(const path of files){
  const text=readFileSync(path,"utf8");
  try{
   if(path.endsWith(".ts")){transpiler.transformSync(text);checked++;}
   else if(path.endsWith(".json")){JSON.parse(text);checked++;}
   else if(path.endsWith(".go")){const gofmt=Bun.which("gofmt");if(gofmt===null){skipped.push(path);continue;}const run=Bun.spawnSync([gofmt,"-e",path],{stdout:"pipe",stderr:"pipe"});if(run.exitCode!==0)bad.push(path+": "+String(run.stderr).slice(-300));else checked++;}
   else if(path.endsWith(".py")){const run=Bun.spawnSync(["python3","-I","-c","import ast,sys;ast.parse(open(sys.argv[1],encoding='utf8').read())",path],{stderr:"pipe"});if(run.exitCode!==0)bad.push(path+": "+String(run.stderr).slice(-300));else checked++;}
  }catch(error){bad.push(path+": "+String((error as Error).message).slice(0,300));}
 }
 console.log("H219-SYNTAX checked "+checked+" go-skipped "+skipped.length);
 expect(checked).toBeGreaterThan(10);
 expect(bad).toEqual([]);
});
''')
print(os.path.relpath(os.path.join(syn,"test.ts"),ROOT))
Q="🧰️framework/🛍️products/🦑️repo/🔨️modules/🎫️tickets"
purge=os.path.join(OUT,"purge");
def copy_to(rel,source):
    dest=os.path.join(purge,rel);os.makedirs(os.path.dirname(dest),exist_ok=True);shutil.copy(source,dest)
fixture=members.get(Q+"/🧪️tests/🧫️fixtures/🧹️purge-generated/🧹️cases.json") or os.path.join(ROOT,Q+"/🧪️tests/🧫️fixtures/🧹️purge-generated/🧹️cases.json")
copy_to("🧪️tests/🧫️fixtures/🧹️purge-generated/🧹️cases.json",fixture)
copy_to("🧪️tests/🧹️purge-generated/🐍️.py",os.path.join(ROOT,Q+"/🧪️tests/🧹️purge-generated/🐍️.py"))
copy_to("🧬️schema/🔣️.json",os.path.join(ROOT,Q+"/🧬️schema/🔣️.json"))
os.makedirs(os.path.join(purge,"t"),exist_ok=True)
open(os.path.join(purge,"t","test.ts"),"w",encoding="utf8").write('''import {expect,test} from "bun:test";
import {join,dirname} from "node:path";
test("the staged purge fixture equals the independent Python model, its tracked flags equal git ls-files of a real repository and its policy equals the schema",()=>{
 const run=Bun.spawnSync(["python3","-I",join(dirname(import.meta.path),"..","🧪️tests","🧹️purge-generated","🐍️.py"),"check"]);
 expect(String(run.stdout)+String(run.stderr)).toMatch(/\\d+ cases, 0 failures/u);
 expect(run.exitCode).toBe(0);
});
''')
print(os.path.relpath(os.path.join(purge,"t","test.ts"),ROOT))
os.makedirs(os.path.join(OUT,"hdiutil","t"),exist_ok=True)
shutil.copy(os.path.join(ROOT,T,"🧰️scripts/H305/hdiutil-test.ts"),os.path.join(OUT,"hdiutil","t","test.ts"))
print(os.path.relpath(os.path.join(OUT,"hdiutil","t","test.ts"),ROOT))
os.makedirs(os.path.join(OUT,"go","t"),exist_ok=True)
shutil.copy(os.path.join(ROOT,T,"🧰️scripts/H305/go-test.ts"),os.path.join(OUT,"go","t","test.ts"))
json.dump({rel:os.path.relpath(where[rel],ROOT) for rel in where if rel.startswith(Q+"/") and not rel.endswith(".ts")},open(os.path.join(OUT,"go","t","staged.json"),"w",encoding="utf8"),ensure_ascii=False,indent=1)
print(os.path.relpath(os.path.join(OUT,"go","t","test.ts"),ROOT))
