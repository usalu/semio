"""🧱️ Writes the stage `a-request-with-one-size-is-refused-at-once`: the gate on the text of `a-failed-measurement-counts-in-full-stage` (the end of the gate chain) plus its test. Usage: python3 -I one-size-stage.py"""
import hashlib, json, os, shutil
S = os.path.expanduser("~/.local/share/semio/"); H = "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/"
GATE = H + "🎫️gate/🟦️.ts"; TEST = H + "🧪️tests/🧱️one-size-request/🟦️.ts"; NAME = "a-request-with-one-size-is-refused-at-once-stage"
base = open(S + "a-failed-measurement-counts-in-full-stage/tree/" + GATE, encoding="utf8").read()
old = "shaped=reshapeHostRequestV1(original,bound,hardMegabytes);\n"
assert base.count(old) == 1
new = old + '    if(original.perJobMegabytes===0&&original.minimumMegabytes===original.fixedMegabytes&&original.fixedMegabytes>limit)throw hostCapacityErrorV1("memoryNeverFits",{operation:request.operation,minimum:original.fixedMegabytes,total:host.totalMegabytes,floor:host.totalMegabytes-limit,capacity:limit,needed:original.fixedMegabytes+host.totalMegabytes-limit},environment);\n'
test = '''/** 🧱️ Contract: a request with one size only (nothing per job, a declared minimum equal to the whole) cannot run smaller, so above the most this machine can ever give one request it is refused at its first look, in English and German, whatever runs or is free; at that size it is admitted. The rows are the never-fits vectors of the independent Python oracle.
 * @see ../🚫️never-fits/🐍️.py
 * @see ../../🎫️gate/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {mkdtempSync,realpathSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import {testPythonV1} from "../../../../📦️packages/🟦️typescript/🧪️testing/🧰️toolchain/🟦️.ts";
import {newHostCapacityIdV1,readHostCapacityPolicyV1,withHostCapacityV1,type HostRequestV1,type HostSampleV1} from "../../🟦️.ts";
import shipped from "../../../../../../🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔣️policy.json";

const python=testPythonV1()??Bun.which("python3")??"python3",oracle=fileURLToPath(new URL("../🚫️never-fits/🐍️.py",import.meta.url));
const rows=(()=>{const done=Bun.spawnSync([python,"-I",oracle]);if(done.exitCode!==0)throw Error(new TextDecoder().decode(done.stderr));return JSON.parse(new TextDecoder().decode(done.stdout)) as {total:number;megabytes:number;verdict:string}[];})();
const policy=readHostCapacityPolicyV1({...shipped.hostCapacity,wait:{...shipped.hostCapacity.wait,pollMilliseconds:10,progressMilliseconds:20,sampleMaximumAgeMilliseconds:0}} as never);
const roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});

const admit=async(total:number,megabytes:number,language:string):Promise<number|string>=>{
 const directory=mkdtempSync(join(realpathSync(tmpdir()),"one-size-request-")),controller=new AbortController(),deadline=setTimeout(()=>controller.abort(),3000);roots.push(directory);
 const host=():HostSampleV1=>({version:1,atMs:Date.now(),platform:"darwin",cores:10,totalMegabytes:total,availableMegabytes:total,pressure:"normal",swapUsedMegabytes:0,swapOutMegabytesPerSecond:0,load:0,openFiles:1000,openFilesMaximum:245760,attachedImages:null});
 const request={id:newHostCapacityIdV1(),operation:"exec",priority:"batch",minimumJobs:1,preferredJobs:1,fixedMegabytes:megabytes,minimumMegabytes:megabytes,perJobMegabytes:0,cpuPerJob:1} as HostRequestV1;
 const control={signal:controller.signal,remainingMilliseconds:()=>null,publish:async()=>undefined,yieldContinuation:async()=>undefined};
 try{return await withHostCapacityV1({directory,policy,request,control,environment:{LANG:language},write:()=>undefined,sample:async()=>({host:host(),swappedOutMegabytes:0})},async granted=>granted.reservedMegabytes);}
 catch(error){return (error as Error).message;}
 finally{clearTimeout(deadline);}
};

test("one megabyte above the most the machine can ever give one request is refused at once with need, maximum and what to do, in both languages; the maximum itself is admitted",async()=>{
 expect(rows.length).toBeGreaterThan(0);
 for(const total of new Set(rows.map(row=>row.total))){
  const most=rows.find(row=>row.total===total&&row.verdict==="admit")!.megabytes,above=rows.find(row=>row.total===total&&row.verdict!=="admit")!.megabytes;
  expect(await admit(total,most,"en_US.UTF-8"),`${total} MB host, ${most} MB`).toBe(most);
  for(const [language,advice] of [["en_US.UTF-8","It cannot run here: use a machine with more memory"],["de_DE.UTF-8","Es kann hier nicht laufen: einen Rechner mit mehr Speicher verwenden"]] as const){
   const started=Date.now(),answer=String(await admit(total,above,language));
   expect(answer,`${total} MB host, ${above} MB`).toContain(advice);
   expect(answer).toContain(`${above} MB`);expect(answer).toContain(`${most} MB`);
   expect(Date.now()-started).toBeLessThan(2000);
  }
 }
},60000);
'''
root = S + NAME
shutil.rmtree(root, ignore_errors=True)
for path, text in ((GATE, base.replace(old, new)), (TEST, test)):
    os.makedirs(os.path.dirname(root + "/tree/" + path)); open(root + "/tree/" + path, "w", encoding="utf8").write(text)
json.dump({"version": 1, "id": NAME, "lane": "agent", "title": "A request that cannot run smaller and asks more than this machine can ever give is refused at once, not reshaped and left waiting; on the text of a-failed-measurement-counts-in-full", "after": ["a-failed-measurement-counts-in-full-stage"], "bases": {GATE: hashlib.sha256(base.encode()).hexdigest(), TEST: None}, "deletes": []}, open(root + "/stage.json", "w", encoding="utf8"), ensure_ascii=False, indent=1)
