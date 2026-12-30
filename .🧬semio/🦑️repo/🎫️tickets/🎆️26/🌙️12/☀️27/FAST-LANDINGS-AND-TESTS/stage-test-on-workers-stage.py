"""🛰️ Builds `stage-test-on-workers-stage` on `check-group-2c-a-stage` and `bounce-names-the-machine-stage` (joined before by `bounce-on-group-2.py`): `repo stage test` offers its files to workers first and prepares an overlay only for what is left. usage: python3 -I stage-test-on-workers-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';H='/Users/ueli/.local/share/semio/';G=H+'check-group-2c-a-stage/tree/';S=H+'stage-test-on-workers-stage/'
L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/';T=L+'🎭️stage-run/'
shutil.rmtree('/Users/ueli/.local/share/semio/stage-test-on-workers-stage',ignore_errors=True);os.makedirs(S+'base');bases={}
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
B=H+'check-bounce-final-stage/tree/'
def text(p):return open(next(r for r in (B+p,G+p,R+p) if os.path.exists(r)),'rb').read()
def edit(p,*pairs):
    b=text(p);h=hashlib.sha256(b).hexdigest();bases[p]=h;open(S+'base/'+h,'wb').write(b);t=b.decode()
    for a,c in pairs:assert t.count(a)==1,(p,t.count(a),a[:80]);t=t.replace(a,c)
    put(p,t)
def new(p,t):bases[p]=None;put(p,t)
new(T+'🛰️fleet/🟦️.ts','''/** 🛰️ `repo stage test` on workers: every file is offered to the fleet by itself, and this machine runs only what no worker answered. An overlay costs minutes on this machine, a worker applies the stage to its own replica and refuses when a base differs.
 * @see ../../🛰️remote/🟦️.ts `landRemoteFleetV1` */
import type {LandChangesetV1,LandPolicyV1} from "../../🟦️.ts";
import {landFleetCircuitV1} from "../../🛰️remote/🛑️circuit/🟦️.ts";
import type {LandRemoteOutcomeV1,LandRemotePortV1} from "../../🛰️remote/🟦️.ts";
import protocol from "./🔣️.json" with {type:"json"};

type LandRemoteFieldsV1=Omit<Extract<LandRemoteOutcomeV1,Readonly<{kind:"verdict"}>>,"kind">;
/** ✅️ What a worker found for one file: green, or red with the lines of the run. */
export type StageFleetVerdictV1=Readonly<{file:string;worker:string;seconds:number;passed:boolean;lines:readonly string[]}>;
/** 🎛️ How long this machine waits for a first and for every further answer before it starts itself, and how many files are offered at once. */
export type StageFleetPolicyV1=Readonly<{headStartMilliseconds:number;silenceMilliseconds:number;parallel:number}>;
export const STAGE_FLEET_POLICY_V1:StageFleetPolicyV1=Object.freeze({...protocol.policy});
/** 📨️ The offers of one run: `verdicts` as they arrive; `take` withdraws a file from the fleet and answers the verdict it already has. */
export type StageFleetOffersV1=Readonly<{verdicts:ReadonlyMap<string,StageFleetVerdictV1>;settled:()=>Promise<void>;take:(file:string)=>StageFleetVerdictV1|undefined;close:()=>void}>;

/** ⚖️ The verdict a worker's answer holds for `file`; nothing when the file did not run to its end there: only a run that names no gap for the file counts. */
export function stageFleetVerdictV1(file:string,fields:LandRemoteFieldsV1,open:readonly Readonly<{file:string}>[]=[]):StageFleetVerdictV1|undefined{
 if([...open,...fields.notVerified??[],...fields.expired??[]].some(row=>row.file===file))return undefined;
 const red=fields.failures?.some(row=>row.file===file)===true;
 if(!red&&!fields.passed)return undefined;
 return Object.freeze({file,worker:fields.worker,seconds:fields.seconds,passed:!red,lines:fields.lines});
}

/** 📨️ Offers each file of `files` by itself, `policy.parallel` at once; after the circuit's number of refusals without a scheduler nothing more is offered. */
export function stageFleetOffersV1(input:Readonly<{files:readonly string[];changeset:LandChangesetV1;language:"en"|"de";notice:(line:string)=>void;answered:(verdict:StageFleetVerdictV1)=>void;signal?:AbortSignal}>,port:LandRemotePortV1,limits:LandPolicyV1,policy:StageFleetPolicyV1=STAGE_FLEET_POLICY_V1,now:()=>number=Date.now):StageFleetOffersV1{
 const verdicts=new Map<string,StageFleetVerdictV1>(),stops=new Map(input.files.map(file=>[file,new AbortController()] as const)),circuit=landFleetCircuitV1(limits.gates.fleetCircuit),queue=[...input.files],begin=now();
 let last=begin;
 const work=async():Promise<void>=>{
  for(let file=queue.shift();file!==undefined;file=queue.shift()){
   const own=stops.get(file)!.signal;
   if(own.aborted||input.signal?.aborted||circuit.open())continue;
   const answer=await port({gate:{kind:"tests",paths:[file]},changeset:input.changeset,language:input.language,notice:input.notice,signal:input.signal===undefined?own:AbortSignal.any([own,input.signal])}).catch(()=>undefined);
   if(own.aborted||answer===undefined)continue;
   circuit.record(answer);
   const verdict=answer.kind==="unavailable"?undefined:stageFleetVerdictV1(file,answer,answer.kind==="partial"?answer.open:[]);
   if(verdict===undefined)continue;
   last=now();verdicts.set(file,verdict);input.answered(verdict);
  }
 };
 const done=Promise.all(Array.from({length:Math.min(policy.parallel,input.files.length)},work)).then(()=>{});
 const settled=async():Promise<void>=>{
  let over=false;void done.then(()=>{over=true;});
  while(!over&&!input.signal?.aborted&&now()-last<(verdicts.size?policy.silenceMilliseconds:policy.headStartMilliseconds))await Promise.race([done,new Promise(next=>setTimeout(next,Math.min(250,policy.headStartMilliseconds)))]);
 };
 return Object.freeze({verdicts,settled,take:(file:string)=>{const held=verdicts.get(file);if(held===undefined)stops.get(file)?.abort();return held;},close:()=>{queue.length=0;for(const stop of stops.values())stop.abort();}});
}
''')
new(T+'🛰️fleet/🔣️.json',json.dumps({"$schema":"./🧬️schema/🔣️.json","version":1,"policy":{"headStartMilliseconds":30000,"silenceMilliseconds":90000,"parallel":4}},ensure_ascii=False,indent=1)+'\n')
new(T+'🛰️fleet/🧬️schema/🔣️.json',json.dumps({"$schema":"http://json-schema.org/draft-07/schema#","title":"StageFleet","type":"object","additionalProperties":False,"required":["$schema","version","policy"],"properties":{"$schema":{"type":"string"},"version":{"const":1},"policy":{"type":"object","additionalProperties":False,"required":["headStartMilliseconds","silenceMilliseconds","parallel"],"properties":{"headStartMilliseconds":{"type":"integer","minimum":1,"description":"How long this machine waits for the first answer of a worker before it prepares an overlay itself; the offers stay open meanwhile."},"silenceMilliseconds":{"type":"integer","minimum":1,"description":"Once a worker has answered: how long without a further answer before this machine starts on the rest."},"parallel":{"type":"integer","minimum":1,"description":"How many files are offered at once."}}}}},ensure_ascii=False,indent=1)+'\n')
edit(T+'🟦️.ts',
 ('import {landLiveTextV1} from "../📖️live-read/🟦️.ts";\n','import {landLiveTextV1} from "../📖️live-read/🟦️.ts";\nimport {landRemoteFleetV1,type LandRemotePortV1} from "../🛰️remote/🟦️.ts";\nimport {stagedTextDigestV1} from "../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🧾️text/🟦️.ts";\nimport {stageFleetOffersV1,STAGE_FLEET_POLICY_V1,type StageFleetOffersV1,type StageFleetPolicyV1,type StageFleetVerdictV1} from "./🛰️fleet/🟦️.ts";\n'),
 ('"tests"|"typecheck"|"affected">&{','"tests"|"typecheck"|"affected">&{remote?:LandRemotePortV1|null;fleet?:StageFleetPolicyV1;'),
 ('/** 🧪️ `repo stage test`: runs the named test files','''/** 📨️ Offers the files to the fleet; nothing when this run has no fleet (`remote: null`, or a replaced test runner without a fleet of its own). */
function stageOffersV1(request:StageRunRequestV1,ports:StageRunPortsV1,changeset:LandChangesetV1,files:readonly string[],policy:LandPolicyV1):StageFleetOffersV1|undefined{
 const port=ports.remote===undefined?ports.tests===undefined?landRemoteFleetV1(request.root,request.environment,{},policy):undefined:ports.remote??undefined;
 if(port===undefined||!files.length)return undefined;
 const staged=stagedTextDigestV1(changeset.entries).slice(0,12),notice=request.notice??(()=>{}),told=(verdict:StageFleetVerdictV1):void=>notice(stageRunTextV1(request.language,verdict.passed?"fleet.passed":"fleet.failed",{file:verdict.file,worker:verdict.worker,seconds:verdict.seconds,text:staged}));
 const allowed=files.filter(file=>!landBannedOnWorkerV1(realpathSync(request.root),realpathSync(request.root),[file],request.language));
 if(!allowed.length)return undefined;
 notice(stageRunTextV1(request.language,"fleet.offered",{count:allowed.length}));
 return stageFleetOffersV1({files:allowed,changeset,language:request.language,notice,answered:told,...request.signal?{signal:request.signal}:{}},port,policy,ports.fleet??STAGE_FLEET_POLICY_V1,ports.now);
}

/** 📍️ The named files as checkout paths when each is a test this stage or the live tree holds; nothing otherwise, then the overlay names what is wrong. */
function stageNamedV1(request:StageRunRequestV1,changeset:LandChangesetV1,policy:LandPolicyV1):readonly string[]|undefined{
 const operations=new Map(changeset.entries.map(entry=>[entry.path,entry.op]));
 try{const paths=request.files.map(file=>landPathV1(request.root,request.cwd??process.cwd(),file,policy));return paths.length&&paths.every(path=>operations.get(path)==="write"||operations.get(path)===undefined&&existsSync(join(request.root,path)))?paths:undefined;}catch{return undefined;}
}

/** 🧪️ `repo stage test`: offers the files to workers first and prepares an overlay only for what they leave; runs the named test files'''),
 (' return withStageOverlayV1(request,ports,async(overlay,changeset,policy)=>{\n  let files=namedFilesV1(request,overlay,policy),unselected',''' if(!existsSync(request.directory)||!statSync(request.directory).isDirectory())throw refuseStageRunV1("missing","stage.missing",{directory:request.directory});
 const early=landChangesetV1(realpathSync(request.directory),ports.policy??readLandPolicyV1()),named=stageNamedV1(request,early,ports.policy??readLandPolicyV1());
 let offers=named===undefined?undefined:stageOffersV1(request,ports,early,named,ports.policy??readLandPolicyV1());
 const staged=stagedTextDigestV1(early.entries).slice(0,12),answered=(verdict:StageFleetVerdictV1):readonly string[]=>[text(verdict.passed?"fleet.passed":"fleet.failed",{file:verdict.file,worker:verdict.worker,seconds:verdict.seconds,text:staged}),...verdict.passed?[]:verdict.lines];
 try{
 if(offers!==undefined&&named!==undefined){
  await offers.settled();
  if(named.every(file=>offers!.verdicts.has(file))){
   const rows=named.map(file=>offers!.verdicts.get(file)!);
   return {version:1,command:"test",stage:request.directory,overlay:"",status:request.signal?.aborted?"cancelled":rows.every(row=>row.passed)?"passed":"failed",seconds:seconds(begin,now),lines:rows.flatMap(answered)} as StageRunResultV1;
  }
  if(!request.signal?.aborted)notice(text("fleet.here",{count:named.filter(file=>!offers!.verdicts.has(file)).length}));
 }
 return await withStageOverlayV1(request,ports,async(overlay,changeset,policy)=>{
  let files=namedFilesV1(request,overlay,policy),unselected'''),
 ('  notice(text("progress.tests",{count:files.length}));\n  let failed=false,','  offers??=stageOffersV1(request,ports,changeset,files,policy);\n  notice(text("progress.tests",{count:files.length}));\n  let failed=false,'),
 ('   notice(text("progress.test",{index:index+1,count:files.length,file}));\n   const outcome:LandTestOutcomeV1=','   const there=offers?.take(file);\n   if(there!==undefined){lines.push(...answered(there));failed||=!there.passed;continue;}\n   notice(text("progress.test",{index:index+1,count:files.length,file}));\n   const outcome:LandTestOutcomeV1='),
 ('''status,seconds:seconds(begin,now),lines:[...lines,...stageOmittedHintsV1(lines,request.language)]} as StageRunResultV1;
 });
}

/** 🔬️ `repo stage typecheck`''','''status,seconds:seconds(begin,now),lines:[...lines,...stageOmittedHintsV1(lines,request.language)]} as StageRunResultV1;
 });
 }finally{offers?.close();}
}

/** 🔬️ `repo stage typecheck`'''))
b=text(T+'🟦️.ts').decode()
import re
i=re.search(r'import \{([^}]*)\} from "\.\./🔬️gates/🟦️\.ts";',b);t=open(S+'tree/'+T+'🟦️.ts',encoding='utf8').read();t=t.replace(i[0],'import {landBannedOnWorkerV1,'+i[1]+'} from "../🔬️gates/🟦️.ts";',1)
t=t.replace("checkout-test offload off, the machine state of the live checkout), with a progress line per file and cancellation between files. */\nexport async function stageTestV1","the machine state of the live checkout), with a progress line per file and cancellation between files. */\nexport async function stageTestV1",1);put(T+'🟦️.ts',t)
g=text(L+'🔬️gates/🟦️.ts').decode();n=g.count('bannedOnWorkerV1');assert g.count('const bannedOnWorkerV1=')==1
edit(L+'🔬️gates/🟦️.ts',('const bannedOnWorkerV1=','/** 🚫️ Whether the ban list keeps one of the files off every worker. */\nexport const landBannedOnWorkerV1='))
t=open(S+'tree/'+L+'🔬️gates/🟦️.ts',encoding='utf8').read();put(L+'🔬️gates/🟦️.ts',re.sub(r'(?<![A-Za-z])bannedOnWorkerV1','landBannedOnWorkerV1',t))
b=text(T+'📖️texts/🔣️.json').decode();a='    "none.tests": {'
add={"fleet.offered":("Offering {count} test file(s) to the workers; an overlay is prepared here only for what they leave","Biete {count} Testdatei(en) den Arbeitsrechnern an; ein Overlay entsteht hier nur für den Rest"),"fleet.passed":("{file}: passed on {worker} in {seconds} s, staged text {text}","{file}: auf {worker} bestanden, {seconds} s, vorbereiteter Text {text}"),"fleet.failed":("{file}: failed on {worker} in {seconds} s, staged text {text}","{file}: auf {worker} gescheitert, {seconds} s, vorbereiteter Text {text}"),"fleet.here":("{count} test file(s) without an answer from a worker: preparing the overlay here; the offers stay open meanwhile","{count} Testdatei(en) ohne Antwort eines Arbeitsrechners: bereite das Overlay hier vor; die Angebote bleiben derweil offen")}
edit(T+'📖️texts/🔣️.json',(a,''.join('    '+json.dumps(k)+': {\n      "en": '+json.dumps(e,ensure_ascii=False)+',\n      "de": '+json.dumps(d,ensure_ascii=False)+'\n    },\n' for k,(e,d) in add.items())+a))
json.loads(open(S+'tree/'+T+'📖️texts/🔣️.json',encoding='utf8').read())
C='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🔬️checkout-test/'
new(C+'🧾️text/🟦️.ts','''/** 🧾️ One checksum for the whole staged text of a gate: the paths in order of their code units, each with its operation and the checksum of what it leaves. The machine that ran the gate answers with it, and the caller takes no answer that names another text.
 * @see ./🧪️tests/🔣️.json */
import {createHash} from "node:crypto";

/** 🧾️ The part of a changeset entry that says what lies on disk. */
export type StagedTextRowV1=Readonly<{path:string;op:"write"|"delete";after?:string|null}>;

const sha256=(bytes:Uint8Array|string):string=>createHash("sha256").update(bytes).digest("hex");

/** 🧾️ The checksum of a staged text: SHA-256 of the UTF-8 JSON array of `[path, op, checksum or null]`, sorted by the UTF-16 code units of the path. */
export const stagedTextDigestV1=(entries:readonly StagedTextRowV1[]):string=>sha256(JSON.stringify(entries.map(row=>[row.path,row.op,row.op==="write"?row.after??null:null] as const).sort((left,right)=>left[0]<right[0]?-1:left[0]>right[0]?1:0)));

/** 🔏️ Hands on bytes only when they are the ones their checksum names. */
export async function provenBytesV1(after:string,read:(after:string)=>Promise<Uint8Array>):Promise<Uint8Array>{
 const bytes=await read(after),found=sha256(bytes);
 if(found!==after)throw Error(`staged text ${after.slice(0,12)} arrived as ${found.slice(0,12)}`);
 return bytes;
}

/** 💽️ The checksum of what lies on disk at the staged paths (`read` answers the bytes, `undefined` without a file): equal to `stagedTextDigestV1` exactly when every write is there and every delete is gone. */
export const stagedDiskDigestV1=(entries:readonly StagedTextRowV1[],read:(path:string)=>Uint8Array|undefined):string=>stagedTextDigestV1(entries.map(row=>{const bytes=read(row.path);return bytes===undefined?{path:row.path,op:"delete" as const}:{path:row.path,op:"write" as const,after:sha256(bytes)};}));

/** 🔎️ The first entry whose file is not what the staged text says (`read` answers the bytes on disk, `undefined` without a file); nothing when all are. */
export function stagedTextDriftV1(entries:readonly StagedTextRowV1[],read:(path:string)=>Uint8Array|undefined):string|undefined{
 return entries.find(row=>{const bytes=read(row.path);return row.op==="delete"?bytes!==undefined:bytes===undefined||sha256(bytes)!==row.after;})?.path;
}
''')
vec=[["empty",[]],["write and delete, given out of order",[{"path":"b/🧪️.ts","op":"write","after":"b"*64},{"path":"a.ts","op":"delete"}]],["the same in order",[{"path":"a.ts","op":"delete"},{"path":"b/🧪️.ts","op":"write","after":"b"*64}]],["another content",[{"path":"a.ts","op":"delete"},{"path":"b/🧪️.ts","op":"write","after":"c"*64}]],["two paths whose order differs between code units and code points",[{"path":"a🧪b.ts","op":"write","after":"b"*64},{"path":"a️b.ts","op":"write","after":"c"*64}]],["another path",[{"path":"a.tsx","op":"delete"},{"path":"b/🧪️.ts","op":"write","after":"b"*64}]]]
dig=lambda rows:hashlib.sha256(json.dumps(sorted([[x['path'],x['op'],x.get('after')] for x in rows],key=lambda x:x[0].encode('utf-16-be')),ensure_ascii=False,separators=(',',':')).encode()).hexdigest()
new(C+'🧾️text/🧪️tests/🔣️.json',json.dumps({"version":1,"cases":[{"name":n,"entries":e,"digest":dig(e)} for n,e in vec]},ensure_ascii=False,indent=1)+chr(10))
new(C+'🧾️text/🧪️tests/🟦️.ts','''/** 🧪️ Laws of the staged text's checksum: the digests come from an independent Python reading (`stage-test-on-workers-stage.py`, json and hashlib). */
import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import fixture from "./🔣️.json" with {type:"json"};
import {provenBytesV1,stagedDiskDigestV1,stagedTextDigestV1,stagedTextDriftV1,type StagedTextRowV1} from "../🟦️.ts";

const sha=(text:string):string=>createHash("sha256").update(text).digest("hex"),bytes=(text:string):Uint8Array=>new TextEncoder().encode(text);

test("the digest equals the independent one, whatever the order, and changes with a path, an operation or a content",()=>{
 for(const row of fixture.cases)expect(stagedTextDigestV1(row.entries as readonly StagedTextRowV1[]),row.name).toBe(row.digest);
 expect(fixture.cases[1]!.digest).toBe(fixture.cases[2]!.digest);
 expect(new Set(fixture.cases.map(row=>row.digest)).size).toBe(5);
});

test("bytes that are not the named ones are refused, and a file that differs, lacks or should be gone is named",async()=>{
 expect(await provenBytesV1(sha("a"),async()=>bytes("a"))).toEqual(bytes("a"));
 await expect(provenBytesV1(sha("a"),async()=>bytes("b"))).rejects.toThrow("arrived as");
 const entries=[{path:"w.ts",op:"write",after:sha("w")},{path:"d.ts",op:"delete"}] as const,disk=(files:Record<string,string>)=>(path:string)=>files[path]===undefined?undefined:bytes(files[path]!);
 expect(stagedTextDriftV1(entries,disk({"w.ts":"w"}))).toBeUndefined();
 expect(stagedTextDriftV1(entries,disk({"w.ts":"x"}))).toBe("w.ts");
 expect(stagedTextDriftV1(entries,disk({}))).toBe("w.ts");
 expect(stagedTextDriftV1(entries,disk({"w.ts":"w","d.ts":""}))).toBe("d.ts");
 expect(stagedDiskDigestV1(entries,disk({"w.ts":"w"}))).toBe(stagedTextDigestV1(entries));
 for(const files of [{"w.ts":"x"},{},{"w.ts":"w","d.ts":""}] as readonly Record<string,string>[])expect(stagedDiskDigestV1(entries,disk(files))).not.toBe(stagedTextDigestV1(entries));
});
''')
edit(C+'📐️policy/🟦️.ts',('cut:CheckoutTestCutV1;result:unknown}>;','cut:CheckoutTestCutV1;text?:string;result:unknown}>;'))
j=text(C+'🧬️schema/🔣️.json').decode();a='      "required": ["version", "origin", "cut", "result"],\n';i=j.index('    "Result": {');k=j.index('"result": {',i);assert j.count(a)>=1
b=text(C+'🧬️schema/🔣️.json');h=hashlib.sha256(b).hexdigest();bases[C+'🧬️schema/🔣️.json']=h;open(S+'base/'+h,'wb').write(b)
j=j[:k]+'"text": {"type": "string", "pattern": "^[0-9a-f]{64}$", "description": "The checksum of the staged text the machine ran on (see the module text): only a run with an overlay has one, and every such run has it."},\n        '+j[k:]
for lang,t in (('      "detail.not-json": "the result is not JSON",','      "detail.text": "{origin} ran on another staged text than the one asked for (asked {asked}, answered {answered})",'),('      "detail.not-json": "das Ergebnis ist kein JSON",','      "detail.text": "{origin} lief auf einem anderen vorbereiteten Text als dem verlangten (verlangt {asked}, gemeldet {answered})",')):
    assert j.count(lang)==1;j=j.replace(lang,lang+chr(10)+t)
json.loads(j);put(C+'🧬️schema/🔣️.json',j)
edit(C+'🔌️client/🟦️.ts',('    const answer=parsed as CheckoutTestResultV1;\n','    const answer=parsed as CheckoutTestResultV1,asked=input.overlay===undefined?undefined:stagedTextDigestV1(input.overlay.value.entries);\n    if(answer.text!==asked)return local("remote-failed-local-redo",checkoutTestBothV1("detail.text",{origin:answer.origin,asked:asked?.slice(0,12)??"none",answered:answer.text?.slice(0,12)??"none"}),undefined,ran);\n'),
 ('import {shipOffloadActionV1,type OffloadUploadStageV1} from "../../📜️action/🟦️.ts";\n','import {shipOffloadActionV1,type OffloadUploadStageV1} from "../../📜️action/🟦️.ts";\nimport {stagedTextDigestV1} from "../🧾️text/🟦️.ts";\n'))
w=text(C+'👷️worker/🟦️.ts').decode();first=w[w.index('import '):];first=first[:first.index(chr(10))+1]
edit(C+'👷️worker/🟦️.ts',(first,first+'import {provenBytesV1} from "../🧾️text/🟦️.ts";\n'),
 ('read:after=>inputs!(checkoutTestOverlayInputV1(after))','read:after=>provenBytesV1(after,name=>inputs!(checkoutTestOverlayInputV1(name)))'),
 ('     return{exitCode:streams.exitCode,stderr:streams.stderr,stdout:new TextEncoder().encode(JSON.stringify({version:1,origin:input.replica.origin,cut,result}))};\n    },\n   };\n  }\n','     return{exitCode:streams.exitCode,stderr:streams.stderr,stdout:new TextEncoder().encode(JSON.stringify({version:1,origin:input.replica.origin,cut,...text===undefined?{}:{text},result}))};\n    },\n   };\n  }\n'),
 ('    async finish(streams){\n     release();\n     const text=new TextDecoder(),tail=text.decode(streams.stdout)+text.decode(streams.stderr);','    async finish(streams){\n     const text=built.text?.();\n     release();\n     const decoder=new TextDecoder(),tail=decoder.decode(streams.stdout)+decoder.decode(streams.stderr);'),
 ('parsed=brokenParseCargoV1(text.decode(streams.stdout),','parsed=brokenParseCargoV1(decoder.decode(streams.stdout),'),
 ('tail:text.decode(streams.stderr).slice(','tail:decoder.decode(streams.stderr).slice('),
 ('else try{result=JSON.parse(text.decode(streams.stdout));}catch{return streams;}\n     return{exitCode','else try{result=JSON.parse(decoder.decode(streams.stdout));}catch{return streams;}\n     return{exitCode'),
 ('Promise<Readonly<{directory:string;dispose:()=>void}>>;','Promise<Readonly<{directory:string;text?:()=>string;dispose:()=>void}>>;'),
 ('and hands it back with its disposal. */','and hands it back with its disposal and with `text`, which reads the staged paths back from disk; it is asked after the run, so a test that changed its own staged files answers with another text, which the caller does not take, nor an answer without one. */'))
rw=text(L+'👷️remote-worker/🟦️.ts').decode();fs=[l for l in rw.split(chr(10)) if 'from "node:fs"' in l][0]
edit(L+'👷️remote-worker/🟦️.ts',(fs,fs.replace('{','{readFileSync,',1) if 'readFileSync' not in fs else fs),
 ('import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";\n','import { refuseBuildV1 } from "../../📖️texts/🟦️.ts";\nimport {stagedDiskDigestV1,stagedTextDriftV1} from "../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🧾️text/🟦️.ts";\n'),
 ('   await landBuildOverlayV1(root,directory,changeset,{},limits);\n','   await landBuildOverlayV1(root,directory,changeset,{},limits);\n   const onDisk=(path:string):Uint8Array|undefined=>{try{return readFileSync(join(directory,path));}catch{return undefined;}},drift=stagedTextDriftV1(request.entries,onDisk);\n   if(drift!==undefined)throw Error("staged-text-differs: "+drift);\n'),
 ('   return {directory,dispose:','   return {directory,text:()=>stagedDiskDigestV1(request.entries,onDisk),dispose:'))
new(T+'🛰️fleet/🧪️tests/🟦️.ts','''/** 🧪️ `repo stage test` on workers: what a worker answered counts, what it did not runs here, and without a rest no overlay is prepared. */
import {expect,test} from "bun:test";
import {existsSync,mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {dirname,join} from "node:path";
import Ajv from "ajv";
import policy from "../🔣️.json" with {type:"json"};
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import {stageFleetVerdictV1} from "../🟦️.ts";
import {STAGE_RUN_PROTOCOL_V1,stageTestV1} from "../../🟦️.ts";
import {landHashV1,readLandPolicyV1,landChangesetV1} from "../../../🟦️.ts";
import {stagedTextDigestV1} from "../../../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🧾️text/🟦️.ts";
import type {LandRemoteOutcomeV1,LandRemotePortV1} from "../../../🛰️remote/🟦️.ts";

const FILES=["🧰️framework/m/🧪️tests/a.ts","🧰️framework/m/🧪️tests/b.ts","🧰️framework/m/🧪️tests/c.ts"] as const;
const put=(root:string,path:string,text:string)=>{mkdirSync(dirname(join(root,path)),{recursive:true});writeFileSync(join(root,path),text);};
type Answer="passed"|"failed"|"open"|"not-verified"|"expired"|"no-machine"|"unreachable"|"fault"|"silent";
const answerOf=(file:string,kind:Exclude<Answer,"fault"|"silent">):LandRemoteOutcomeV1=>{
 const fields={worker:"g1-m99",seconds:1.5,passed:kind==="passed",lines:["line of "+file],...kind==="failed"?{failures:[{file,names:["case"],detail:"red"}]}:{},...kind==="not-verified"?{notVerified:[{file,missing:"tool"}]}:{},...kind==="expired"?{expired:[{file,holder:"busy"}]}:{}};
 return kind==="no-machine"?{kind:"unavailable",reason:"no-idle-machine",detail:"",submitted:true}:kind==="unreachable"?{kind:"unavailable",reason:"infrastructure",detail:"",submitted:false}:kind==="open"?{kind:"partial",...fields,open:[{file,reason:"x",detail:""}]}:{kind:"verdict",...fields};
};
const run=async(answers:Readonly<Record<string,Answer>>|null,here:(file:string)=>boolean=()=>true,files:readonly string[]=FILES)=>{
 const directory=mkdtempSync(join(tmpdir(),"stage-fleet-"));
 try{
  const live=join(directory,"live"),stage=join(directory,"stage"),seen={built:0,ran:[] as string[],asked:[] as string[],lines:[] as string[]};
  for(const file of FILES)put(live,file,"old");put(live,"MODULE.bazel","");mkdirSync(join(live,".cache"),{recursive:true});put(stage,"tree/"+FILES[0],"new");
  writeFileSync(join(stage,"stage.json"),JSON.stringify({version:1,id:"stage",lane:"T1",title:"t",bases:{[FILES[0]]:landHashV1(new TextEncoder().encode("old"))},deletes:[]}));
  const remote:LandRemotePortV1=async request=>{
   const [file]=request.gate.paths as [string],kind=answers![file]!;seen.asked.push(file);
   if(kind==="fault")throw Error("lost");
   if(kind==="silent")return await new Promise(done=>request.signal!.addEventListener("abort",()=>done({kind:"unavailable",reason:"cancelled",detail:""}),{once:true}));
   return answerOf(file,kind);
  };
  const result=await stageTestV1({root:live,directory:stage,files,language:"en",environment:{},notice:line=>{seen.lines.push(line);}},{rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},journal:null,overlayBase:join(directory,"base"),policy:readLandPolicyV1(),remote:answers===null?null:remote,fleet:{headStartMilliseconds:200,silenceMilliseconds:300,parallel:4},
   build:async(_root,overlay)=>{seen.built++;for(const file of FILES)put(overlay,file,"x");},
   tests:async request=>{const [file]=request.files as [string];seen.ran.push(file);return here(file)?{passed:true,lines:[]}:{passed:false,lines:["red here"],failures:[{file,names:[],detail:"red"}]};}});
  return {...seen,result,text:stagedTextDigestV1(landChangesetV1(stage).entries),left:existsSync(join(directory,"base"))};
 }finally{rmSync(directory,{recursive:true,force:true});}
};

test("the policy satisfies its schema, as ajv judges it",()=>{const validate=new Ajv({strict:true}).compile(schema);expect(validate(policy),JSON.stringify(validate.errors)).toBe(true);});

test("when workers answer every file nothing is prepared and nothing runs here; the lines name the machine and the staged text",async()=>{
 const green=await run({[FILES[0]]:"passed",[FILES[1]]:"passed",[FILES[2]]:"passed"});
 expect([green.result.status,green.built,green.ran,green.left,green.result.overlay]).toEqual(["passed",0,[],false,""]);
 for(const file of FILES)expect(green.result.lines.some(line=>line.includes(file)&&line.includes("g1-m99")&&line.includes(green.text.slice(0,12))),file).toBe(true);
 const red=await run({[FILES[0]]:"passed",[FILES[1]]:"failed",[FILES[2]]:"passed"});
 expect([red.result.status,red.built,red.ran]).toEqual(["failed",0,[]]);
 expect(red.result.lines.join("\\n")).toContain("line of "+FILES[1]);
});

test("a file without a full run on a worker runs here, alone, and its verdict here counts",async()=>{
 for(const kind of ["open","not-verified","expired","no-machine","fault","silent"] as const){
  const green=await run({[FILES[0]]:"passed",[FILES[1]]:kind,[FILES[2]]:"passed"});
  expect([green.result.status,green.built,green.ran],kind).toEqual(["passed",1,[FILES[1]]]);
  expect((await run({[FILES[0]]:"passed",[FILES[1]]:kind,[FILES[2]]:"passed"},file=>file!==FILES[1])).result.status,kind).toBe("failed");
 }
 const both=await run({[FILES[0]]:"failed",[FILES[1]]:"open",[FILES[2]]:"passed"});
 expect([both.result.status,both.ran]).toEqual(["failed",[FILES[1]]]);
},60000);

test("a fleet nobody reaches costs the head start only, and a run without a fleet asks nobody",async()=>{
 const begin=Date.now(),none=await run({[FILES[0]]:"unreachable",[FILES[1]]:"unreachable",[FILES[2]]:"unreachable"});
 expect([none.result.status,none.ran]).toEqual(["passed",[...FILES]]);expect(Date.now()-begin).toBeLessThan(20000);
 const alone=await run(null);
 expect([alone.result.status,alone.ran,alone.asked]).toEqual(["passed",[...FILES],[]]);
},60000);

test("a green answer that names a gap for the file is no verdict, and a red one that does not name it neither",()=>{
 const fields={worker:"w",seconds:1,passed:true,lines:[]};
 expect(stageFleetVerdictV1("a",fields)?.passed).toBe(true);
 expect(stageFleetVerdictV1("a",{...fields,notVerified:[{file:"a",missing:"x"}]})).toBeUndefined();
 expect(stageFleetVerdictV1("a",{...fields,passed:false})).toBeUndefined();
 expect(stageFleetVerdictV1("a",{...fields,passed:false,failures:[{file:"a",names:[],detail:""}]})?.passed).toBe(false);
});
''')
edit(C+'🧪️tests/🟦️.ts',
 ('import type {TestFileNeedsOutcomeV1} from "../../../../🔬️test-file/🧰️needs/🟦️.ts";\n','import type {TestFileNeedsOutcomeV1} from "../../../../🔬️test-file/🧰️needs/🟦️.ts";\nimport {stagedTextDigestV1} from "../🧾️text/🟦️.ts";\n'),
 ('return{directory:overlay,dispose:()=>{reads.push("disposed");}};};\n const {ask}=fixture({overlay:port,','return{directory:overlay,text:()=>stagedTextDigestV1(asked.entries),dispose:()=>{reads.push("disposed");}};};\n const {ask}=fixture({overlay:port,'),
 (' const drift=fixture({overlay:port,worker:{digest:()=>sha("other")}}),',' const silent=fixture({overlay:async asked=>({...await port(asked),text:undefined}),worker:{digest:file=>({"x/a.ts":sha("old"),"x/gone.ts":sha("g")} as Record<string,string|undefined>)[file]},argv:(_,file)=>program(file,"process.exit(0);")}),unnamed=await silent.ask("x/a.ts",{overlay:{value,bytes}});\n expect(unnamed.kind,"an answer that does not name the staged text it ran on is not taken").toBe("local");\n const drift=fixture({overlay:port,worker:{digest:()=>sha("other")}}),'))
json.dump({"version":1,"id":"stage-test-on-workers-stage","lane":"agent","title":"repo stage test offers its files to workers first; an overlay only for what is left","after":["check-group-2c-a-stage","bounce-names-the-machine-stage"],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')
