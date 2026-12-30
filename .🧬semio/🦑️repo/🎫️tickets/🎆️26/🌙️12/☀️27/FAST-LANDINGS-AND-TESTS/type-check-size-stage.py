"""📏️ Builds `type-check-books-its-peak-stage` anew, on top of `lent-cargo-books-what-it-needs-stage`: the need of a lent type check is learned per size from the runs that gave a verdict, and a check that memory ended is no verdict. Usage: python3 -I type-check-size-stage.py"""
import hashlib,json,os,re,shutil
R='/Users/ueli/Documents/semio/';H='/Users/ueli/.local/share/semio/';ID='type-check-books-its-peak-stage';S=H+ID+'/';UNDER=H+'lent-cargo-books-what-it-needs-stage/tree/'
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/';T=B+'🔬️typecheck/';C=B+'🌐️remote-execution/🚀️offload/🔬️checkout-test/'
old=H+ID+'.before-peak-per-size'
if os.path.isdir(S) and not os.path.isdir(old):os.rename(S,old)
shutil.rmtree(S,ignore_errors=True);os.makedirs(S+'base');bases={}
def keep(path):
    source=(UNDER if os.path.exists(UNDER+path) else R)+path;raw=open(source,'rb').read();digest=hashlib.sha256(raw).hexdigest();bases[path]=digest;open(S+'base/'+digest,'wb').write(raw);return raw.decode()
def put(path,text):
    os.makedirs(os.path.dirname(S+'tree/'+path),exist_ok=True);open(S+'tree/'+path,'w',encoding='utf8').write(text)
def new(path,text):
    assert not os.path.exists(R+path),path;bases[path]=None;put(path,text)
def sub(text,old,replacement,count=1):
    assert text.count(old)==count,(text.count(old),old);return text.replace(old,replacement)

policy=keep(C+'📐️policy/🟦️.ts')
policy=sub(policy,"""/** 🔑️ The key under which the measured peaks of one kind of gate are kept: a test file by its path, every other gate (type check, cargo) by its kind. */
export const checkoutTestPeakKeyV1=(klass:RemoteExecutionNeedClassV1,file:string):string=>klass==="test-file"?`${klass}_${createHash("sha256").update(file).digest("hex").slice(0,16)}`:klass;""","""/** 📐️ The size step of a type check that names `files` files: 0 up to the first step of `../📏️typecheck-size/🔣️.json`. */
export const checkoutTypecheckStepV1=(files:number):number=>typecheckSize.steps.filter(limit=>files>limit).length;

/** 🔑️ The key under which the measured peaks of one kind of gate are kept: a test file by its path, a type check by its size step, cargo by its kind. */
export const checkoutTestPeakKeyV1=(klass:RemoteExecutionNeedClassV1,file:string,files=0):string=>klass==="test-file"?`${klass}_${createHash("sha256").update(file).digest("hex").slice(0,16)}`:klass==="typecheck"?`${klass}_${checkoutTypecheckStepV1(files)}`:klass;

/** 📚️ The learned peak of a type check of `files` files: of its own size step, else of the next larger measured one, else of the whole class (`typecheck`, as kept before sizes), else none.
 * @see ../🧪️tests/📏️typecheck-size/🔣️.json */
export function checkoutTypecheckLearnedV1(files:number,read:(key:string)=>number|undefined):number|undefined{
 for(let step=checkoutTypecheckStepV1(files);step<=typecheckSize.steps.length;step++){const found=read("typecheck_"+step);if(found!==undefined)return found;}
 return read("typecheck");
}""")
start=policy.index('/** 🎓️ Whether the measured peak');end=policy.index('\n',policy.index('export const checkoutTestTeachesPeakV1',start))+1
policy=policy[:start]+"""/** 🎓️ Whether the measured peak of an answered gate says what its class needs: a cargo gate that built no crate measured only its own launcher, and a type check teaches only when it ended with its totals over at least one file, so the compiler had loaded. Pure.
 * @see ../🧪️tests/🎟️lent-cargo/🐍️.py, ../🧪️tests/📏️typecheck-size/🐍️.py */
export function checkoutTestTeachesPeakV1(klass:RemoteExecutionNeedClassV1,result:unknown):boolean{
 if(klass==="cargo")return((result as {built?:readonly string[]}).built?.length??0)>0;
 if(klass!=="typecheck")return true;
 const answer=result as {exitCode?:number;tail?:string},totals=/^typecheck: (?:passed|bestanden|FAILED|FEHLGESCHLAGEN),.*?(\\d+) (?:files|Dateien) \\(/mu.exec(answer.tail??"");
 return(answer.exitCode===0||answer.exitCode===1)&&totals!==null&&Number(totals[1])>0;
}
"""+policy[end:]
first=policy.index('\nimport ')
policy=policy[:first]+'\nimport typecheckSize from "../📏️typecheck-size/🔣️.json" with {type:"json"};'+policy[first:]
put(C+'📐️policy/🟦️.ts',policy)

client=keep(C+'🔌️client/🟦️.ts')
client=sub(client,'checkoutTestPeakKeyV1,','checkoutTestPeakKeyV1,checkoutTypecheckLearnedV1,')
client=sub(client,'peakKey=checkoutTestPeakKeyV1(klass,input.file);','files=input.overlay?.value.gate.paths.length??0,peakKey=checkoutTestPeakKeyV1(klass,input.file,files),learned=klass==="typecheck"?checkoutTypecheckLearnedV1(files,key=>readUnitPeakV1(peaks,key,1)):readUnitPeakV1(peaks,peakKey,1);')
client=sub(client,'checkoutTestNeedV1(input.needMegabytes,readUnitPeakV1(peaks,peakKey,1),undefined,klass)','checkoutTestNeedV1(input.needMegabytes,learned,undefined,klass)')
put(C+'🔌️client/🟦️.ts',client)
new(C+'📏️typecheck-size/🔣️.json','{"version":1,"steps":[40,120]}\n')

run=keep(T+'🟦️.ts')
run=sub(run,'if(status===null&&!stopped){fail(new Error([signal??"UNKNOWN",diagnostics.trim()].filter(Boolean).join("\\n")));return;}','if(!stopped&&(status===null||typecheckOutOfMemoryV1(status,signal,diagnostics))){fail(typecheckCompilerEndV1(status,signal,diagnostics));return;}')
run=sub(run,'/** ⚙️ Runs the compiler script under','''/** 🧠️ Whether memory ended the compiler: killed or aborted by the system, or its heap was exhausted. */
export const typecheckOutOfMemoryV1=(status:number|null,signal:string|null,output:string):boolean=>signal==="SIGKILL"||signal==="SIGABRT"||status===134||status===137||/heap out of memory/u.test(output);

/** 🔚️ The error of a compiler that ended without a verdict: memory is no failure of the code, the check was not served (exit 75), so a lending caller runs it elsewhere. */
export const typecheckCompilerEndV1=(status:number|null,signal:string|null,output:string):Error=>typecheckOutOfMemoryV1(status,signal,output)?refuseTypecheckV1("unserved","compiler.memory",{signal:signal??String(status)}):new Error([signal??"UNKNOWN",output.trim()].filter(Boolean).join("\\n"));

/** ⚙️ Runs the compiler script under''')
pattern='throw refuseTypecheckV1("cancelled","cancelled");throw refuseTypecheckV1("failed","compiler.failed",'
found=run.count(pattern);assert found>=1
run=run.replace(pattern,'throw refuseTypecheckV1("cancelled","cancelled");if((error as {code?:string}|null)?.code==="unserved")throw error;throw refuseTypecheckV1("failed","compiler.failed",')
put(T+'🟦️.ts',run)

capacity=keep(T+'🛂️capacity/🟦️.ts')
for key in ('capacity.never-fits','capacity.short-grant'):
    capacity=sub(capacity,f'refuseTypecheckV1("refused","{key}"',f'refuseTypecheckV1("unserved","{key}"')
put(T+'🛂️capacity/🟦️.ts',capacity)

texts=keep(T+'📖️texts/🔣️.json')
anchor=re.search(r'^([ \t]*)"compiler\.failed":',texts,re.M);assert anchor
texts=texts[:anchor.start()]+anchor.group(1)+'"compiler.memory": '+json.dumps({"en":"The type check gave no verdict: memory ended the compiler ({signal}). This says nothing about the code; run it on a machine with more free memory or again later","de":"Die Typprüfung gab kein Urteil: der Speicher hat den Compiler beendet ({signal}). Das sagt nichts über den Code; auf einem Rechner mit mehr freiem Speicher oder später erneut ausführen"},ensure_ascii=False)+',\n'+texts[anchor.start():]
json.loads(texts);put(T+'📖️texts/🔣️.json',texts)

lent=keep(C+'🧪️tests/🎟️lent-cargo/🟦️.ts')
lent=sub(lent,'{kind:"typecheck",exitCode:0,tail:""}','{kind:"typecheck",exitCode:0,tail:"typecheck: passed, 1 files (0 importers), 0 errors elsewhere not counted, 1 s"}')
lent=sub(lent,'test("the command of a lent cargo gate sees the grant of its job; a type check and a test gate keep their environment"','test("the command of a lent cargo gate and of a lent type check sees the grant of its job; a test gate keeps its environment"')
put(C+'🧪️tests/🎟️lent-cargo/🟦️.ts',lent)

worker=keep(C+'👷️worker/🟦️.ts')
worker=sub(worker,'...jobsPaid===undefined?{}:{reserved:true,jobsPaid},','...jobsPaid===undefined?typecheck?{reserved:true}:{}:{reserved:true,jobsPaid},')
put(C+'👷️worker/🟦️.ts',worker)
vectors=keep(C+'🧪️tests/🎟️lent-cargo/🔣️.json')
vectors,hits=re.subn(r'("gate": "typecheck",\s*"granted": true,\s*"sees": )false',r'\1true',vectors);assert hits==1
put(C+'🧪️tests/🎟️lent-cargo/🔣️.json',vectors)
oracle=keep(C+'🧪️tests/🎟️lent-cargo/🐍️.py')
oracle=sub(oracle,'return row["gate"]=="cargo" and row["granted"]','return row["gate"] in ("cargo","typecheck") and row["granted"]')
put(C+'🧪️tests/🎟️lent-cargo/🐍️.py',oracle)

L=C+'🧪️tests/📏️typecheck-size/'
ok=lambda files,code=0,word='passed':{"exitCode":code,"tail":f"typecheck: {word}, {files} {'Dateien' if word in('bestanden','FEHLGESCHLAGEN') else 'files'} (0 importers), 0 errors elsewhere not counted, 9 s"}
new(L+'🔣️.json',json.dumps({
 "learned":[
  {"id":"own step","files":8,"peaks":{"typecheck_0":2008,"typecheck_1":4408,"typecheck":3613},"learned":2008},
  {"id":"unknown step takes the next larger","files":8,"peaks":{"typecheck_1":4408,"typecheck":3613},"learned":4408},
  {"id":"no larger step takes the class","files":121,"peaks":{"typecheck_0":2008,"typecheck":3613},"learned":3613},
  {"id":"nothing measured","files":41,"peaks":{},"learned":None}],
 "teaches":[
  {"id":"passed","result":ok(12),"teaches":True},
  {"id":"failed with errors","result":ok(12,1,'FAILED'),"teaches":True},
  {"id":"German","result":ok(12,0,'bestanden'),"teaches":True},
  {"id":"no file","result":ok(0),"teaches":False},
  {"id":"ended before the compiler loaded","result":{"exitCode":1,"tail":"The type check was not started"},"teaches":False},
  {"id":"not served","result":{"exitCode":75,"tail":""},"teaches":False}],
 "ends":[
  {"status":None,"signal":"SIGKILL","output":"","memory":True},
  {"status":None,"signal":"SIGABRT","output":"","memory":True},
  {"status":134,"signal":None,"output":"","memory":True},
  {"status":2,"signal":None,"output":"FATAL ERROR: JavaScript heap out of memory","memory":True},
  {"status":None,"signal":"SIGTERM","output":"","memory":False},
  {"status":2,"signal":None,"output":"a.ts(1,1): error TS2322","memory":False}]},indent=1)+'\n')
new(L+'🐍️.py','''"""🐍️ The independent reading of which peak a size takes, which answer teaches and which end is memory."""
import json,re,sys
corpus,steps=json.load(open(sys.argv[1],encoding="utf8")),json.load(open(sys.argv[2],encoding="utf8"))["steps"]
def learned(row):
    own=sum(1 for limit in steps if row["files"]>limit)
    for key in [f"typecheck_{step}" for step in range(own,len(steps)+1)]+["typecheck"]:
        if key in row["peaks"]:
            return row["peaks"][key]
    return None
def teaches(result):
    for line in result["tail"].split("\\n"):
        words=line.split(" ")
        if words[0]=="typecheck:" and words[1].rstrip(",") in ("passed","bestanden","FAILED","FEHLGESCHLAGEN"):
            found=re.search(r"(\\d+) (files|Dateien) \\(",line)
            return result["exitCode"] in (0,1) and bool(found) and int(found[1])>0
    return False
def memory(row):
    return row["signal"] in ("SIGKILL","SIGABRT") or row["status"] in (134,137) or "heap out of memory" in row["output"]
json.dump({"learned":[learned(row) for row in corpus["learned"]],"teaches":[teaches(row["result"]) for row in corpus["teaches"]],"ends":[memory(row) for row in corpus["ends"]]},sys.stdout)
''')
new(L+'🟦️.ts','''/** 📏️ Law: the need of a lent type check is learned per size from runs that gave a verdict, and a check that memory ended is not served, never a failed one. */
import {expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {join} from "node:path";
import {requireTestToolV1} from "../../../../../../../../../../🔨️modules/🏃️process/🧪️testing/🧰️toolchain/🟦️.ts";
import * as typecheck from "../../../../../🔬️typecheck/🟦️.ts";
import * as policy from "../../📐️policy/🟦️.ts";
import {withTypecheckCompilerCapacityV1} from "../../../../../🔬️typecheck/🛂️capacity/🟦️.ts";
import corpus from "./🔣️.json" with {type:"json"};

test("which peak a size takes, which answer teaches and which end is memory agree with the independent Python reading",()=>{
 const found=spawnSync(requireTestToolV1("python"),[join(import.meta.dir,"🐍️.py"),join(import.meta.dir,"🔣️.json"),join(import.meta.dir,"..","..","📏️typecheck-size","🔣️.json")],{encoding:"utf8"});
 expect(found.status,found.stderr).toBe(0);
 const theirs=JSON.parse(found.stdout) as {learned:(number|null)[];teaches:boolean[];ends:boolean[]};
 expect(theirs.learned).toEqual(corpus.learned.map(row=>row.learned));expect(theirs.teaches).toEqual(corpus.teaches.map(row=>row.teaches));expect(theirs.ends).toEqual(corpus.ends.map(row=>row.memory));
});

test("a type check takes the peak of its size, else of the next larger one, else of the class",()=>{
 for(const row of corpus.learned)expect(policy.checkoutTypecheckLearnedV1(row.files,key=>(row.peaks as Record<string,number>)[key])??null,row.id).toBe(row.learned);
 expect([8,41,121].map(files=>policy.checkoutTestPeakKeyV1("typecheck","",files))).toEqual(["typecheck_0","typecheck_1","typecheck_2"]);
});

test("only a check that ended with its totals over some file teaches",()=>{
 for(const row of corpus.teaches)expect(policy.checkoutTestTeachesPeakV1("typecheck",row.result),row.id).toBe(row.teaches);
});

test("under the grant of its job the inner check starts, however much it would book alone, and its heap stays within the grant",async()=>{
 const seen=await withTypecheckCompilerCapacityV1({},undefined,async environment=>environment.NODE_OPTIONS??"",(async(_options:unknown,body:(handle:unknown)=>Promise<string>)=>body({inherited:true,bypassed:false,reservedMegabytes:2457,jobs:1,environment:{}})) as never);
 expect(seen).toContain("--max-old-space-size=2457");
});

test("a compiler that memory ended leaves the check not served, any other end stays what it was",()=>{
 for(const row of corpus.ends)expect((typecheck.typecheckCompilerEndV1(row.status,row.signal,row.output) as {code?:string}).code,JSON.stringify(row)).toBe(row.memory?"unserved":undefined);
});
''')
json.dump({"version":1,"id":ID,"lane":"agent","title":"A lent type check books what its size measured, and memory is never a red check","after":["lent-cargo-books-what-it-needs-stage"],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2)
print(len(bases),'files; catches rethrowing',found)
