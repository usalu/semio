"""🕳️ Builds `empty-runs-are-red-stage`: a call that names files and runs no test ends with exit 4, a worker's answer without a row for its file is no verdict, a test file that does not load is a red of its own, and a verdict carries how many cases passed, failed and were skipped; a file with skipped cases only shows nothing. Usage: python3 -I empty-runs-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';H='/Users/ueli/.local/share/semio/';N='empty-runs-are-red-stage';S=H+N+'/';LAYERS=[R]
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/';F=B+'🔬️test-file/';L=B+'🚉️land/'
shutil.rmtree('/Users/ueli/.local/share/semio/empty-runs-are-red-stage',ignore_errors=True);os.makedirs(S+'base');bases={}
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
def edit(p,*pairs):
    b=open(next(r for r in LAYERS if os.path.exists(r+p))+p,'rb').read();h=hashlib.sha256(b).hexdigest();bases[p]=h;open(S+'base/'+h,'wb').write(b);t=b.decode()
    for a,c in pairs:assert t.count(a)==1,(p[-50:],t.count(a),a[:90]);t=t.replace(a,c)
    put(p,t)
def new(p,t):bases[p]=None;put(p,t)
edit(F+'⌨️command/🟦️.ts',
 ('/** ▶️ Runs `repo test-file [--json]','/** 🕳️ The exit code of a call that named files and ran no test: nothing failed and nothing is proven. */\nexport const TEST_FILE_NOTHING_EXIT_V1=4;\n\n/** ▶️ Runs `repo test-file [--json]'),
 ('3 no file failed but capacity or unmet requirements prevented verification.','3 no file failed but capacity or unmet requirements prevented verification, 4 no test ran for the named files.'),
 ('committed=true;return result.status==="passed"?refused?2:0:','committed=true;\n   if(result.files.length===0&&!refused){const absent=options.files.filter(file=>!existsSync(resolve(directory,file))&&!existsSync(resolve(root,file)));notice(testFileTextV1(shown,"nothing.ran",{count:options.files.length,exit:TEST_FILE_NOTHING_EXIT_V1,absent:absent.join(", ")||"-"}));return TEST_FILE_NOTHING_EXIT_V1;}\n   return result.status==="passed"?refused?2:0:'))
import re
t=open(S+'tree/'+F+'⌨️command/🟦️.ts',encoding='utf8').read();m=re.search(r'import \{([^}]*)\} from "node:fs";',t);assert m,'fs import'
if 'existsSync' not in m[1]:t=t.replace(m[0],'import {existsSync,'+m[1]+'} from "node:fs";',1);put(F+'⌨️command/🟦️.ts',t)
def own(p,messages):new(p,json.dumps({"messages":messages},ensure_ascii=False,indent=2)+'\n')
own(F+'📖️texts/🕳️no-test/🔣️.json',{"nothing.ran":{"en":"[test-file] NO TEST RAN, this is no pass: {count} named path(s) led to no test (exit {exit}). `repo test <changed file>` looks for the tests a change affects; to run a test file itself: repo test-file <test file>. Not found: {absent}","de":"[test-file] KEIN TEST LIEF, das ist kein Bestehen: {count} genannte(r) Pfad(e) führten zu keinem Test (Exit {exit}). `repo test <geänderte Datei>` sucht die Tests, die eine Änderung betrifft; eine Testdatei selbst startet: repo test-file <Testdatei>. Nicht gefunden: {absent}"}})
MERGE=lambda folder,why:('import texts from "./🔣️.json" with {type:"json"};\n','import shared from "./🔣️.json" with {type:"json"};\nimport own from "./'+folder+'/🔣️.json" with {type:"json"};\n\n/** 🧩️ The sentences every program reads and '+why+', which only TypeScript says. */\nconst texts={...shared,messages:{...shared.messages,...own.messages}};\n')
edit(F+'📖️texts/🟦️.ts',MERGE('🕳️no-test','the one of a call that ran no test'))
edit(F+'🧪️tests/🟦️.ts',('import texts from "../📖️texts/🔣️.json" with {type:"json"};\n','import sharedTexts from "../📖️texts/🔣️.json" with {type:"json"};\nimport ownTexts from "../📖️texts/🕳️no-test/🔣️.json" with {type:"json"};\n'),
 ('\ntest("every text exists in both languages with exactly its placeholders','\nconst texts={messages:{...sharedTexts.messages,...ownTexts.messages}};\ntest("every text exists in both languages with exactly its placeholders'))
edit(F+'🩻️failures/🟦️.ts',
 ('function bunV1(lines','/** 💥️ An error outside every test: Bun prints it without the name of a test, so a comparison of names never sees it. When no test ran at all the file does not load. */\nexport const TEST_FILE_LOAD_FAILURE_V1="(the file does not load)",TEST_FILE_LOOSE_FAILURE_V1="(an error outside every test)";\n/** 💥️ The name and first line of the errors outside every test in the output of a Bun run, `undefined` when there is none. */\nexport function testFileLooseFailureV1(output:string):TestFileFailureV1|undefined{\n const found=/^# Unhandled error between tests\\r?\\n-+\\r?\\n([\\s\\S]*?)^-+\\s*$/mu.exec(output.replace(ANSI,""));\n if(found===null)return undefined;\n const body=found[1]!.split("\\n").filter(line=>line.trim()!==""),start=body.findIndex(row=>/^\\s*(?:\\w*[Ee]rror)\\b[^\\n]*:/u.test(row));\n return Object.freeze({name:/^\\s*[1-9]\\d* pass\\s*$/mu.test(output)?TEST_FILE_LOOSE_FAILURE_V1:TEST_FILE_LOAD_FAILURE_V1,detail:joined(start<0?body:body.slice(start,start+1))});\n}\n\nfunction bunV1(lines'),
 ('  block.push(line);\n }\n return found;\n}\n\nfunction cargoV1','  block.push(line);\n }\n const loose=testFileLooseFailureV1(lines.join("\\n"));\n if(loose!==undefined)found.set(loose.name,loose.detail);\n return found;\n}\n\nfunction cargoV1'))
edit(L+'🔬️gates/🟦️.ts',
 ('import {selectAffectedTestsV1} from "../../🔬️test-file/🎯️affected/🟦️.ts";\n','import {selectAffectedTestsV1} from "../../🔬️test-file/🎯️affected/🟦️.ts";\nimport {testFileLooseFailureV1} from "../../🔬️test-file/🩻️failures/🟦️.ts";\n'),
 ('every `(fail) <name>` line, timing removed, each name once, sorted. */','every `(fail) <name>` line, timing removed, each name once, sorted; an error outside every test, such as a file that does not load, counts under a name of its own. */'),
 (' return Object.freeze([...new Set([...output.matchAll(/^\\s*\\(fail\\) (.*?)(?: \\[[\\d.]+m?s\\])?\\s*$/gmu)].map(match=>match[1]!.trim()).filter(Boolean))].sort());',' const loose=testFileLooseFailureV1(output);\n return Object.freeze([...new Set([...[...output.matchAll(/^\\s*\\(fail\\) (.*?)(?: \\[[\\d.]+m?s\\])?\\s*$/gmu)].map(match=>match[1]!.trim()).filter(name=>name!==""&&name!=="(unnamed)"),...loose===undefined?[]:[loose.name]])].sort());'),
 ('export function landTestRowsV1(result:unknown,limits:LandPolicyV1=readLandPolicyV1()):','/** 🔢️ How many cases of a run passed, failed and were skipped. */\nexport type LandTestCountsV1=Readonly<{passed:number;failed:number;skipped:number}>;\n/** 🔢️ The counted cases of the rows of a result document, `undefined` when no row counts. */\nexport function landTestCountsV1(result:unknown):LandTestCountsV1|undefined{\n const rows=(result as {files?:readonly {pass?:number;fail?:number;skip?:number}[]}|undefined)?.files?.filter(row=>row.pass!==undefined)??[],sum=(key:"pass"|"fail"|"skip"):number=>rows.reduce((total,row)=>total+(row[key]??0),0);\n return rows.length?Object.freeze({passed:sum("pass"),failed:sum("fail"),skipped:sum("skip")}):undefined;\n}\n/** 🔢️ The sum of counts, `undefined` when none is known. */\nexport function landSumCountsV1(counts:readonly (LandTestCountsV1|undefined)[]):LandTestCountsV1|undefined{\n const known=counts.filter((row):row is LandTestCountsV1=>row!==undefined);\n return known.length?Object.freeze({passed:known.reduce((sum,row)=>sum+row.passed,0),failed:known.reduce((sum,row)=>sum+row.failed,0),skipped:known.reduce((sum,row)=>sum+row.skipped,0)}):undefined;\n}\n/** 🕳️ Whether counted cases show nothing: none passed and none failed, as when every test of the file is skipped on this machine. */\nexport const landNothingShownV1=(counts:LandTestCountsV1|undefined):boolean=>counts!==undefined&&counts.passed===0&&counts.failed===0;\n/** 📍️ Whether the row of `answered` is about the asked file: the same path, or the feature of the case folder the asked adapter lies in, under which a run names every adapter of that case. */\nexport const landRowAnswersV1=(asked:string,answered:string):boolean=>answered===asked||answered.endsWith(".feature")&&dirname(answered)===dirname(asked)&&basename(dirname(dirname(asked)))==="🧪️tests";\n\nexport function landTestRowsV1(result:unknown,limits:LandPolicyV1=readLandPolicyV1(),asked:readonly string[]=[]):'),
 (' for(const row of (result as {files:readonly {file:string;status:string;error?:string;tail?:string;unverified?:readonly unknown[];notRun?:string}[]}).files)',' for(const file of asked)if(!(result as {files:readonly {file:string}[]}).files.some(row=>landRowAnswersV1(file,row.file)))notVerified.push({file,missing:"no test ran for it / kein Test lief dafür",fault:true});\n for(const row of (result as {files:readonly {file:string;status:string;error?:string;tail?:string;unverified?:readonly unknown[];notRun?:string}[]}).files)'),
 ('try{rows=landTestRowsV1(JSON.parse(out.join("\\n")),policy);}','try{const document=JSON.parse(out.join("\\n")) as unknown;rows=landTestRowsV1(document,policy,[file]);counts=landSumCountsV1([counts,landTestCountsV1(document)]);}'),
 ('let red=false,finished=0,last="";','let red=false,finished=0,last="",counts:LandTestCountsV1|undefined;'),
 (',lines,failures,notVerified,expired};\n}\n\n/** ⚙️ The default test run of the gates',',lines,failures,notVerified,expired,...counts===undefined?{}:{counts}};\n}\n\n/** ⚙️ The default test run of the gates'),
 ('failures.push(...done.failures??[]);notVerified.push(...done.notVerified??[]);expired.push(...done.expired??[]);\n     if(','failures.push(...done.failures??[]);notVerified.push(...done.notVerified??[]);expired.push(...done.expired??[]);counts=landSumCountsV1([counts,done.counts]);\n     if('),
 ('export type LandTestOutcomeV1=Readonly<{passed:boolean;','export type LandTestOutcomeV1=Readonly<{passed:boolean;counts?:LandTestCountsV1;'))
t=open(S+'tree/'+L+'🔬️gates/🟦️.ts',encoding='utf8').read();a='/** 🧪️ The lines and typed failures of one `repo test-file --json` document:';assert t.count(a)==1
assert t.count('import {dirname,join,resolve} from "node:path";')==1;t=t.replace('import {dirname,join,resolve} from "node:path";','import {basename,dirname,join,resolve} from "node:path";');i=t.index(a);j=t.index('*/\n',i)+3;doc=t[i:j];t=t[:i]+t[j:];t=t.replace('export function landTestRowsV1(',doc.replace(' */\n','; with `asked`, every file no row answers is left not verified. */\n')+'export function landTestRowsV1(',1);put(L+'🔬️gates/🟦️.ts',t)
edit(L+'🛰️remote/🟦️.ts',
 ('type LandRemoteFieldsV1=Readonly<{worker:string;seconds:number;passed:boolean;','type LandRemoteFieldsV1=Readonly<{worker:string;seconds:number;passed:boolean;counts?:LandTestCountsV1;'),
 ('const rows=landTestRowsV1(done.result,limits);','const rows=landTestRowsV1(done.result,limits,paths);'),
 ('     say("remote.file-ran",{file,worker:done.origin,seconds:done.seconds});\n     verdicts.set(file,{worker:done.origin,seconds:done.seconds,','     say("remote.file-ran",{file,worker:done.origin,seconds:done.seconds});\n     const counts=landTestCountsV1(done.result);\n     verdicts.set(file,{worker:done.origin,seconds:done.seconds,...counts===undefined?{}:{counts},'),
 ('seconds:Math.max(0,...answered.map(row=>row.seconds)),passed:answered.every(row=>row.passed),','seconds:Math.max(0,...answered.map(row=>row.seconds)),...landSumCountsV1(answered.map(row=>row.counts))===undefined?{}:{counts:landSumCountsV1(answered.map(row=>row.counts))!},passed:answered.every(row=>row.passed),'))
t=open(S+'tree/'+L+'🛰️remote/🟦️.ts',encoding='utf8').read();m=re.search(r'import \{([^}]*\blandTestRowsV1\b[^}]*)\} from',t);assert m;t=t.replace(m[0],m[0].replace('landTestRowsV1','landSumCountsV1,landTestCountsV1,landTestRowsV1,type LandTestCountsV1'),1);put(L+'🛰️remote/🟦️.ts',t)
G=L+'🎭️stage-run/'
edit(G+'🛰️fleet/🟦️.ts',('seconds:number;passed:boolean;lines:readonly string[]}>;','seconds:number;passed:boolean;counts?:LandTestCountsV1;lines:readonly string[]}>;'),
 ('import type {LandChangesetV1,LandPolicyV1} from "../../🟦️.ts";\n','import type {LandChangesetV1,LandPolicyV1} from "../../🟦️.ts";\nimport type {LandTestCountsV1} from "../../🔬️gates/🟦️.ts";\n'),
 ('return Object.freeze({file,worker:fields.worker,seconds:fields.seconds,passed:!red,lines:fields.lines});','return Object.freeze({file,worker:fields.worker,seconds:fields.seconds,passed:!red,...fields.counts===undefined?{}:{counts:fields.counts},lines:fields.lines});'))
edit(G+'🟦️.ts',
 ('status:"passed"|"failed"|"unverified"|"cancelled"|"banned";','status:"passed"|"failed"|"unverified"|"cancelled"|"banned"|"nothing";'),
 (' if(port===undefined||!files.length)return undefined;',' if(port===undefined||!files.length||ports.remote===undefined&&request.environment[policy.gates.remote.variable]==="never")return undefined;'),
 ('told=(verdict:StageFleetVerdictV1):void=>notice(stageRunTextV1(request.language,verdict.passed?"fleet.passed":"fleet.failed",{file:verdict.file,worker:verdict.worker,seconds:verdict.seconds,text:staged}));','told=(verdict:StageFleetVerdictV1):void=>notice(stageVerdictLineV1(request.language,verdict,staged));'),
 ('[text(verdict.passed?"fleet.passed":"fleet.failed",{file:verdict.file,worker:verdict.worker,seconds:verdict.seconds,text:staged}),...','[stageVerdictLineV1(request.language,verdict,staged),...'),
 ('/** 📨️ Offers the files to the fleet;','/** 🔢️ Counted cases as the lines show them; `?` for a count nobody gave. */\nconst countedV1=(counts:LandTestCountsV1|undefined):Record<string,string|number>=>({passed:counts?.passed??"?",failed:counts?.failed??"?",skipped:counts?.skipped??"?"});\n/** 🕳️ The one count the sentences of a file that showed nothing name. */\nconst skippedV1=(counts:LandTestCountsV1|undefined):Record<string,number>=>({skipped:counts?.skipped??0});\n/** 🗣️ The line of a verdict a worker gave: green, red, or that skipped cases alone show nothing. */\nconst stageVerdictLineV1=(language:StageRunLanguageV1,verdict:StageFleetVerdictV1,staged:string):string=>stageRunTextV1(language,!verdict.passed?"fleet.counted.failed":landNothingShownV1(verdict.counts)?"fleet.nothing":"fleet.counted.passed",{file:verdict.file,worker:verdict.worker,seconds:verdict.seconds,text:staged,...verdict.passed&&landNothingShownV1(verdict.counts)?skippedV1(verdict.counts):countedV1(verdict.counts)});\n\n/** 📨️ Offers the files to the fleet;'),
 ('rows.every(row=>row.passed)?"passed":"failed"','!rows.every(row=>row.passed)?"failed":rows.some(row=>landNothingShownV1(row.counts))?"nothing":"passed"'),
 ('let failed=false,unverified=unselected!==undefined,banned=false;','let failed=false,unverified=unselected!==undefined,banned=false,nothing=false;'),
 ('failed||=!there.passed;continue;}','failed||=!there.passed;nothing||=landNothingShownV1(there.counts);continue;}'),
 ('   const incomplete=outcome.unverified===true||','   if(outcome.counts!==undefined)lines.push(text(landNothingShownV1(outcome.counts)?"here.nothing":"here.counts",{file,...landNothingShownV1(outcome.counts)?skippedV1(outcome.counts):countedV1(outcome.counts)}));\n   nothing||=landNothingShownV1(outcome.counts);\n   const incomplete=outcome.unverified===true||'),
 (':banned?"banned":"passed";\n  return {version:1,command:"test"',':banned?"banned":nothing?"nothing":"passed";\n  return {version:1,command:"test"'))
t=open(S+'tree/'+G+'🟦️.ts',encoding='utf8').read();m=re.search(r'import \{([^}]*)\} from "\.\./🔬️gates/🟦️\.ts";',t);assert m,'gates import';t=t.replace(m[0],m[0].replace('import {','import {landNothingShownV1,type LandTestCountsV1,',1),1);put(G+'🟦️.ts',t)
new(G+'🧬️schema/🧪️test-result/🔣️.json',json.dumps({"$schema":"http://json-schema.org/draft-07/schema#","title":"The result of repo stage test","description":"The Result of ../🔣️.json with one status more: `nothing`, when a file ran only skipped cases and nothing failed (exit 4). It stands apart because native programs embed that file.","type":"object","additionalProperties":False,"required":["version","command","stage","overlay","status","seconds","lines"],"properties":{"version":{"const":1},"command":{"const":"test"},"stage":{"type":"string"},"overlay":{"type":"string"},"status":{"enum":["passed","failed","unverified","cancelled","banned","nothing"]},"seconds":{"type":"number","minimum":0},"lines":{"type":"array","items":{"type":"string"}}}},ensure_ascii=False,indent=2)+'\n')
edit(G+'⌨️command/🟦️.ts',
 ('result.status==="banned"?5:130;','result.status==="banned"?5:result.status==="nothing"?TEST_FILE_NOTHING_EXIT_V1:130;'),
 ('3 not verified, 130 cancelled. */','3 not verified, 4 a file showed nothing (its cases were all skipped) and nothing failed, 5 a banned file was not run, 130 cancelled. */'))
t=open(S+'tree/'+G+'⌨️command/🟦️.ts',encoding='utf8').read();i=t.index('import ');t=t[:i]+'import {TEST_FILE_NOTHING_EXIT_V1} from "../../../🔬️test-file/⌨️command/🟦️.ts";\n'+t[i:];put(G+'⌨️command/🟦️.ts',t)
EN='{passed} passed, {failed} failed, {skipped} skipped';DE='{passed} bestanden, {failed} gescheitert, {skipped} übersprungen'
own(G+'📖️texts/🔢️counts/🔣️.json',{
 "fleet.counted.passed":{"en":"{file}: passed on {worker} in {seconds} s, "+EN+", staged text {text}","de":"{file}: auf {worker} bestanden, {seconds} s, "+DE+", vorbereiteter Text {text}"},
 "fleet.counted.failed":{"en":"{file}: failed on {worker} in {seconds} s, "+EN+", staged text {text}","de":"{file}: auf {worker} gescheitert, {seconds} s, "+DE+", vorbereiteter Text {text}"},
 "fleet.nothing":{"en":"{file}: NOTHING SHOWN on {worker} in {seconds} s, all {skipped} cases skipped, staged text {text}","de":"{file}: NICHTS GEZEIGT auf {worker}, {seconds} s, alle {skipped} Fälle übersprungen, vorbereiteter Text {text}"},
 "here.counts":{"en":"{file}: ran here, "+EN,"de":"{file}: hier gelaufen, "+DE},
 "here.nothing":{"en":"{file}: NOTHING SHOWN here, all {skipped} cases skipped","de":"{file}: hier NICHTS GEZEIGT, alle {skipped} Fälle übersprungen"},
 "verdict.nothing":{"en":"stage {command} is no pass after {seconds} s: a file ran only skipped cases and showed nothing; nothing failed","de":"stage {command} nach {seconds} s nicht bestanden: eine Datei hat nur übersprungene Fälle und nichts gezeigt; nichts ist fehlgeschlagen"}})
edit(G+'📖️texts/🟦️.ts',MERGE('🔢️counts','those that name counted cases'))
Y=G+'🛰️fleet/🧪️tests/🟦️.ts'
edit(Y,('import type {LandRemoteOutcomeV1,LandRemotePortV1} from "../../../🛰️remote/🟦️.ts";\n','import type {LandRemoteOutcomeV1,LandRemotePortV1} from "../../../🛰️remote/🟦️.ts";\nimport {landNothingShownV1,landSumCountsV1} from "../../../🔬️gates/🟦️.ts";\nimport {runStageCliV1} from "../../⌨️command/🟦️.ts";\nimport resultSchema from "../../🧬️schema/🧪️test-result/🔣️.json" with {type:"json"};\nimport shared from "../../📖️texts/🔣️.json" with {type:"json"};\nimport counted from "../../📖️texts/🔢️counts/🔣️.json" with {type:"json"};\n'),
 ('type Answer="passed"|','type Answer="passed"|"skipped"|'),
 ('passed:kind==="passed",lines:["line of "+file],','passed:kind==="passed"||kind==="skipped",counts:{passed:kind==="passed"?3:0,failed:kind==="failed"?1:0,skipped:kind==="skipped"?2:1},lines:["line of "+file],'),
 ('files:readonly string[]=FILES)=>{','files:readonly string[]=FILES,counts?:Readonly<{passed:number;failed:number;skipped:number}>)=>{'),
 ('return here(file)?{passed:true,lines:[]}:','return here(file)?{passed:true,lines:[],...counts===undefined?{}:{counts}}:'))
t=open(S+'tree/'+Y,encoding='utf8').read()+'''
test("the line of a verdict names passed, failed and skipped cases, and a file with skipped cases only shows nothing, on a worker as here",async()=>{
 const green=await run({[FILES[0]]:"passed",[FILES[1]]:"passed",[FILES[2]]:"passed"});
 for(const line of green.result.lines.filter(text=>text.includes("g1-m99")))expect(line).toContain("3 passed, 0 failed, 1 skipped");
 const there=await run({[FILES[0]]:"passed",[FILES[1]]:"skipped",[FILES[2]]:"passed"});
 expect([there.result.status,there.ran]).toEqual(["nothing",[]]);expect(there.result.lines.find(line=>line.includes(FILES[1]))).toContain("NOTHING SHOWN on g1-m99");
 expect((await run({[FILES[0]]:"failed",[FILES[1]]:"skipped",[FILES[2]]:"passed"})).result.status).toBe("failed");
 const here=await run(null,()=>true,[FILES[0]],{passed:0,failed:0,skipped:4});
 expect(here.result.status).toBe("nothing");expect(here.result.lines.join("\\n")).toContain("all 4 cases skipped");
 const some=await run(null,()=>true,[FILES[0]],{passed:1,failed:0,skipped:4});
 expect(some.result.status).toBe("passed");expect(some.result.lines.join("\\n")).toContain("1 passed, 0 failed, 4 skipped");
},60000);

test("the result with every status satisfies its schema, as ajv judges it, and an unknown status does not",async()=>{
 const validate=new Ajv({strict:true}).compile(resultSchema),shown=(await run({[FILES[0]]:"passed",[FILES[1]]:"skipped",[FILES[2]]:"passed"})).result;
 expect(shown.status).toBe("nothing");expect(validate(shown),JSON.stringify(validate.errors)).toBe(true);
 for(const status of ["passed","failed","unverified","cancelled","banned"])expect(validate({...shown,status})).toBe(true);
 expect(validate({...shown,status:"empty"})).toBe(false);
});

test("the counted sentences exist in both languages with the same places and none hides a shared sentence",()=>{
 const places=(text:string)=>[...text.matchAll(/\\{(\\w+)\\}/gu)].map(match=>match[1]!).sort();
 for(const [key,leaf] of Object.entries(counted.messages)){expect(places(leaf.de),key).toEqual(places(leaf.en));expect(leaf.de).not.toBe(leaf.en);expect(Object.keys(shared.messages)).not.toContain(key);}
});

test("counts add up, unknown ones stay unknown, and only known counts can show nothing",()=>{
 expect(landSumCountsV1([undefined,{passed:1,failed:0,skipped:2},{passed:2,failed:1,skipped:0}])).toEqual({passed:3,failed:1,skipped:2});
 expect([landSumCountsV1([]),landSumCountsV1([undefined])]).toEqual([undefined,undefined]);
 expect([undefined,{passed:0,failed:0,skipped:0},{passed:0,failed:0,skipped:3},{passed:1,failed:0,skipped:3},{passed:0,failed:1,skipped:0}].map(landNothingShownV1)).toEqual([false,true,true,false,false]);
});

test("a run that showed nothing ends with exit 4 and says so in both languages",async()=>{
 for(const [language,word] of [["en","is no pass"],["de","nicht bestanden"]] as const){
  const directory=mkdtempSync(join(tmpdir(),"stage-nothing-"));
  try{
   put(directory,"live/"+FILES[0],"old");put(directory,"live/MODULE.bazel","");mkdirSync(join(directory,"live/.cache"),{recursive:true});put(directory,"stage/tree/"+FILES[0],"new");
   writeFileSync(join(directory,"stage/stage.json"),JSON.stringify({version:1,id:"stage",lane:"T1",title:"t",bases:{[FILES[0]]:landHashV1(new TextEncoder().encode("old"))},deletes:[]}));
   const lines:string[]=[],code=await runStageCliV1(join(directory,"live"),["test",join(directory,"stage"),"--",FILES[0]],{SEMIO_LANGUAGE:language},line=>{lines.push(line);},{directory:join(directory,"live"),notice:()=>{},run:{rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},journal:null,overlayBase:join(directory,"base"),policy:readLandPolicyV1(),remote:async request=>answerOf(request.gate.paths[0]!,"skipped")}});
   expect(code).toBe(4);expect(lines.join("\\n")).toContain(word);
  }finally{rmSync(directory,{recursive:true,force:true});}
 }
},60000);

test("a run that may not ask workers offers nothing and does not say so",async()=>{
 const directory=mkdtempSync(join(tmpdir(),"stage-never-")),lines:string[]=[];
 try{
  put(directory,"live/"+FILES[0],"old");put(directory,"live/MODULE.bazel","");mkdirSync(join(directory,"live/.cache"),{recursive:true});put(directory,"stage/tree/"+FILES[0],"new");
  writeFileSync(join(directory,"stage/stage.json"),JSON.stringify({version:1,id:"stage",lane:"T1",title:"t",bases:{[FILES[0]]:landHashV1(new TextEncoder().encode("old"))},deletes:[]}));
  const stop=new AbortController();
  await stageTestV1({root:join(directory,"live"),directory:join(directory,"stage"),files:[FILES[0]],language:"en",environment:{[readLandPolicyV1().gates.remote.variable]:"never"},notice:line=>{lines.push(line);},signal:stop.signal},{rule:{...STAGE_RUN_PROTOCOL_V1,maximumOverlayCharacters:512},journal:null,overlayBase:join(directory,"base"),policy:readLandPolicyV1(),build:async()=>{stop.abort();throw Error("stopped");}}).catch(()=>undefined);
  expect(lines.join("\\n")).not.toContain("Offering");
 }finally{rmSync(directory,{recursive:true,force:true});}
},60000);
''';put(Y,t)
edit(L+'🧪️tests/📌️pass-cut/🟦️.ts',('const offload=(async(input:{cut?:unknown})=>{sent.push(input.cut);','const offload=(async(input:{cut?:unknown;file:string})=>{sent.push(input.cut);'),('result:{files:[{file:"a.test.ts",status:"passed"}]}};}) as never;','result:{files:[{file:input.file,status:"passed"}]}};}) as never;'))
edit(L+'📒️baseline/🧪️tests/🟦️.ts',('result:{files:[]},exitCode:0,stderr:"",streamed:false,seconds:0};};','result:{files:[{file:input.file,status:"passed"}]},exitCode:0,stderr:"",streamed:false,seconds:0};};'))
edit(F+'🎯️affected/🧪️tests/🟦️.ts',('run:{tables,policy},vitest,affected:{cacheDirectory:cache}});\n   expect(code).toBe(0);','run:{tables,policy},vitest,affected:{cacheDirectory:cache}});\n   expect(code).toBe(row.flags.includes("--dry-run")?0:4);'),
 ('test("executing an empty affected directory returns the shared result"','test("executing an empty affected directory returns the shared result and an exit code that is no pass"'),
 ('member.empty],language);\n  expect(result.code).toBe(0);','member.empty],language);\n  expect(result.code).toBe(4);'),
 ('expect(report).toEqual(member.emptyRun);\n  expect(result.notices.length).toBe(2);','expect(report).toEqual(member.emptyRun);\n  expect(result.notices.length).toBe(3);'))
T=F+'🧪️tests/🕳️nothing-ran/'
SMALL='''const small=():Readonly<{root:string;ports:object;done:()=>void}>=>{
 const root=mkdtempSync(join(tmpdir(),"semio-no-test-")),base=readTestFilePolicyV1();
 mkdirSync(join(root,"area/shared/🧪️tests"),{recursive:true});writeFileSync(join(root,"area/shared/🟦️.ts"),"export const shared=1;\\n");writeFileSync(join(root,"area/shared/🧪️tests/🟦️.ts"),'import {test} from "bun:test";\\nimport "../🟦️.ts";\\ntest("x",()=>{});\\n');
 const policy={...base,tables:[{id:"t",root:"area",table:"area/suites.json",owner:"t",route:"x",project:"@s/x",launchers:false}],affected:{...base.affected,scanRoots:["area"]}},tables=new Map([["t",readProcessTestTableV1({version:1,suites:[{id:"shared",budgetMs:300000,typecheck:"none",trees:["shared"]}],codeSuites:[],helpers:[]})]]);
 return {root,ports:{directory:root,run:{tables,policy},affected:{cacheDirectory:join(root,"cache")}},done:()=>rmSync(root,{recursive:true,force:true})};
};
'''
new(T+'🔣️.json',json.dumps({"outputs":[
 {"name":"a missing export","output":"bun test v1.4.2\n\nx.test.ts:\n\n# Unhandled error between tests\n-------------------------------\nSyntaxError: Export named 'nope' not found in module '/w/b.ts'.\n-------------------------------\n\n\n 0 pass\n 1 fail\n 1 error\n","red":["(the file does not load)"],"says":"Export named 'nope'"},
 {"name":"a missing module","output":"\ny.test.ts:\n\n# Unhandled error between tests\n-------------------------------\nerror: Cannot find module './gone.ts' from '/w/y.test.ts'\n-------------------------------\n\n\n 0 pass\n 1 fail\n 1 error\n","red":["(the file does not load)"],"says":"Cannot find module"},
 {"name":"an error after some tests passed","output":"(pass) one [1ms]\n\n# Unhandled error between tests\n-------------------------------\nerror: late\n-------------------------------\n\n 1 pass\n 1 fail\n 1 error\n","red":["(an error outside every test)"],"says":"late"},
 {"name":"a failing test and a loose error","output":"error: expect(1).toBe(2)\n(fail) two [1ms]\n\n# Unhandled error between tests\n-------------------------------\nerror: late\n-------------------------------\n\n 3 pass\n 2 fail\n 1 error\n","red":["(an error outside every test)","two"],"says":"late"},
 {"name":"only a failing test","output":"error: expect(1).toBe(2)\n(fail) two [1ms]\n\n 3 pass\n 1 fail\n","red":["two"],"says":None},
 {"name":"all green","output":"(pass) one [1ms]\n\n 1 pass\n 0 fail\n","red":[],"says":None}],
 "answers":[{"asked":"a/🧪️tests/🟦️.ts","answered":"a/🧪️tests/🟦️.ts","about":True},{"asked":"a/🧪️tests/🟦️.ts","answered":"a/🧪️tests/b.ts","about":False},{"asked":"a/🧪️tests/🟦️.ts","answered":"b/🧪️tests/🟦️.ts","about":False},{"asked":"a/🧪️tests/🥚️case/🟦️.ts","answered":"a/🧪️tests/🥚️case/🥒️.feature","about":True},{"asked":"a/🧪️tests/🥚️case/🟦️.ts","answered":"a/🧪️tests/🍳️other/🥒️.feature","about":False},{"asked":"a/src/case/🟦️.ts","answered":"a/src/case/🥒️.feature","about":False}]},ensure_ascii=False,indent=1)+'\n')
new(T+'🐍️.py','''#!/usr/bin/env python3
"""🐍️ Independent oracle: reads the outputs line by line and names what is red, errors outside every test included."""
import json
import os

with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf-8") as handle:
    FIXTURE = json.load(handle)
ROWS = FIXTURE["outputs"]


def about(asked, answered):
    ours, theirs = asked.split("/"), answered.split("/")
    case = theirs[-1][-8:] == ".feature" and theirs[:-1] == ours[:-1] and len(ours) > 2 and ours[-3] == "🧪️tests"
    return ours == theirs or case


def red(output):
    lines, names = output.split("\\n"), set()
    passed = any(line.strip().endswith(" pass") and line.strip().split(" ")[0] not in ("0", "") for line in lines)
    for line in lines:
        if line.startswith("(fail) "):
            names.add(line[len("(fail) "):].rsplit(" [", 1)[0])
        if line == "# Unhandled error between tests":
            names.add("(an error outside every test)" if passed else "(the file does not load)")
    return sorted(names)


print(json.dumps({"red": [red(row["output"]) for row in ROWS], "about": [about(row["asked"], row["answered"]) for row in FIXTURE["answers"]]}))
''')
new(T+'🟦️.ts','''/** 🕳️ Law: naming files and running no test is no pass, a file that does not load is a red with a name, and a worker's answer without a row for its file is no verdict.
 * @see ../../⌨️command/🟦️.ts
 * @see ../../🩻️failures/🟦️.ts */
import {afterAll,expect,test} from "bun:test";
import {spawnSync} from "node:child_process";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readProcessTestTableV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🗂️suites/🟦️.ts";
import {readTestFilePolicyV1} from "../../🟦️.ts";
import {landFailedTestNamesV1,landRowAnswersV1,landTestCountsV1,landTestRowsV1} from "../../../🚉️land/🔬️gates/🟦️.ts";
import {runTestFileCliV1,TEST_FILE_NOTHING_EXIT_V1} from "../../⌨️command/🟦️.ts";
import {testFileFailuresV1} from "../../🩻️failures/🟦️.ts";
import fixture from "./🔣️.json" with {type:"json"};

'''+SMALL+'''const scratch=mkdtempSync(join(tmpdir(),"semio-nothing-ran-"));afterAll(()=>rmSync(scratch,{recursive:true,force:true}));
const oracle=JSON.parse(spawnSync(process.platform==="win32"?"python":"python3",["-I",join(import.meta.dir,"🐍️.py")],{encoding:"utf8"}).stdout) as {red:string[][];about:boolean[]};

for(const [index,row] of fixture.outputs.entries())test("what is red: "+row.name,()=>{
 expect(landFailedTestNamesV1(row.output)).toEqual(row.red);expect(oracle.red[index]).toEqual(row.red);
 const found=testFileFailuresV1("suite",row.output);
 expect((found?.failures??[]).map(failure=>failure.name).sort()).toEqual(row.red);
 if(row.says!==null)expect(found!.failures.map(failure=>failure.detail).join(" ")).toContain(row.says);
});

test("the names hold for what Bun really prints when a test file does not load",()=>{
 writeFileSync(join(scratch,"b.ts"),"export const other=1;\\n");writeFileSync(join(scratch,"x.test.ts"),'import {nope} from "./b.ts";\\nimport {test} from "bun:test";\\ntest("x",()=>{nope();});\\n');
 const ran=spawnSync(process.execPath,["test","./x.test.ts"],{cwd:scratch,encoding:"utf8",env:{PATH:process.env["PATH"],HOME:scratch,NO_COLOR:"1"}}),output=ran.stdout+"\\n"+ran.stderr;
 expect(ran.status).not.toBe(0);expect(landFailedTestNamesV1(output),output).toEqual(["(the file does not load)"]);
});

test("a changed file that no test reaches, and a word that is no path, end with their own exit code and say what to type, in both languages",async()=>{
 const {root,ports,done}=small();
 try{for(const [language,words] of [["en",["NO TEST RAN","repo test-file <test file>"]],["de",["KEIN TEST LIEF","repo test-file <Testdatei>"]]] as const){
  const notices:string[]=[],lines:string[]=[],code=await runTestFileCliV1(root,["--affected","--json","--","file"],{SEMIO_LANGUAGE:language},line=>{lines.push(line);},{...ports,notice:line=>{notices.push(line);}});
  expect(code).toBe(TEST_FILE_NOTHING_EXIT_V1);expect(code).not.toBe(0);
  for(const word of words)expect(notices.join("\\n")).toContain(word);
  expect(notices.at(-1)).toMatch(/: file$/u);expect(JSON.parse(lines.join("\\n")).files).toEqual([]);
 }}finally{done();}
},60000);

test("only a row about the asked file answers for it: a passed row for another file leaves the asked one not verified, as the Python oracle decides it",()=>{
 const about=fixture.answers.map(row=>landRowAnswersV1(row.asked,row.answered));
 expect(about).toEqual(fixture.answers.map(row=>row.about));expect(oracle.about).toEqual(about);
 for(const row of fixture.answers)expect(landTestRowsV1({files:[{file:row.answered,status:"passed",pass:3,fail:0}]},undefined,[row.asked]).notVerified.map(gap=>gap.file)).toEqual(row.about?[]:[row.asked]);
 expect(landTestRowsV1({files:[{file:"a.ts",status:"passed",pass:1}]},undefined,["a.ts","b.ts"]).notVerified.map(gap=>gap.file)).toEqual(["b.ts"]);
});

test("an answer without any row leaves the asked file not verified, and the cases of the rows are counted",()=>{
 const empty=landTestRowsV1({files:[]},undefined,["a.ts"]);
 expect(empty.notVerified).toMatchObject([{file:"a.ts",fault:true}]);expect(empty.failures).toEqual([]);
 expect(landTestRowsV1({files:[{file:"a.ts",status:"passed",pass:3,fail:0}]},undefined,["a.ts"]).notVerified).toEqual([]);
 expect([landTestCountsV1({files:[]}),landTestCountsV1({files:[{pass:3,fail:1},{pass:2,skip:4}]}),landTestCountsV1({files:[{status:"passed"}]}),landTestCountsV1(undefined)]).toEqual([undefined,{passed:5,failed:1,skipped:4},undefined,undefined]);
});
''')
new(T+'📮️answers.test.ts','''/** 📮️ Law by behaviour alone, so the same bytes are red on a text without the rule: an exit 0 without a passed row for the asked file is no pass of the fleet, and naming no test ends with an exit code of its own.
 * @see ../../../🚉️land/🛰️remote/🟦️.ts `landRemoteFleetV1` */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {readProcessTestTableV1} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧪️testing/🗂️suites/🟦️.ts";
import {readTestFilePolicyV1} from "../../🟦️.ts";
import {readLandPolicyV1} from "../../../🚉️land/🟦️.ts";
import {landFailedTestNamesV1} from "../../../🚉️land/🔬️gates/🟦️.ts";
import {landRemoteFleetV1} from "../../../🚉️land/🛰️remote/🟦️.ts";
import {runTestFileCliV1} from "../../⌨️command/🟦️.ts";

'''+SMALL+'''const ASKED="lib/🧪️tests/🟦️.ts",answer=async(files:readonly object[])=>landRemoteFleetV1("/root",{},{offload:(async()=>({kind:"done",origin:"g1-m99",exitCode:0,seconds:1,stderr:"",streamed:false,result:{files}})) as never,sleep:async()=>{}},readLandPolicyV1())({gate:{kind:"tests",paths:[ASKED]},changeset:{entries:[],bytes:new Map()} as never,language:"en",notice:()=>{}});

test("exit 0 with a passed row for the asked file is a pass",async()=>{expect(await answer([{file:ASKED,status:"passed",pass:2,fail:0}])).toMatchObject({kind:"verdict",passed:true});});
test("exit 0 without any row is no pass",async()=>{const found=await answer([]);expect(found.kind==="verdict"&&found.passed).toBe(false);});
test("exit 0 with a passed row for another file is no pass",async()=>{const found=await answer([{file:"lib/🧪️tests/b.ts",status:"passed",pass:2,fail:0}]);expect(found.kind==="verdict"&&found.passed).toBe(false);});
test("a file that does not load is a red with a name",()=>{expect(landFailedTestNamesV1("\\nx.test.ts:\\n\\n# Unhandled error between tests\\n-------------------------------\\nerror: Cannot find module './gone.ts'\\n-------------------------------\\n\\n 0 pass\\n 1 fail\\n 1 error\\n")).toHaveLength(1);});
test("a word that names no test does not end with exit 0",async()=>{const {root,ports,done}=small();try{expect(await runTestFileCliV1(root,["--affected","--json","--","file"],{SEMIO_LANGUAGE:"en"},()=>{},{...ports,notice:()=>{}})).not.toBe(0);}finally{done();}},60000);
''')
json.dump({"version":1,"id":N,"lane":"agent","title":"A run without a test, a file that does not load and an answer without a row are no pass","after":[],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')
