"""🧑‍⚖️ Adds to `check-group-2c-a-stage` who judged every merged file (module, gate rows, flow, batch, texts, schema). Every replaced text must stand exactly once. usage: python3 -I judged-stage.py"""
import hashlib,json,os
S=os.path.expanduser('~/.local/share/semio/check-group-2c-a-stage/');L='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/';T=S+'tree/'+L
def edit(name,*pairs):
    p=T+name;s=open(p,encoding='utf8').read()
    for a,b in pairs:
        assert s.count(a)==1,(name,s.count(a),a[:90]);s=s.replace(a,b)
    open(p,'w',encoding='utf8').write(s)
new='''/** 🧑‍⚖️ Who judged a merged text: only what the gates of the landing are known to have read counts, a test that ran without a known connection to the file does not.
 * @see ../🔁️recheck/🟦️.ts `landGateInputsV1` @see ../🔬️gates/🟦️.ts `LandGateRowV1` @see ./🧪️tests/🔣️.json */
import type {LandMergedV1} from "../🟦️.ts";
import type {LandSnapshotV1} from "../🔁️recheck/🟦️.ts";
import {landTextV1,type LandLanguageV1} from "../📖️texts/🟦️.ts";

/** ⚖️ What judged one file: the type check, the Rust gate, and the green test files whose import closure or named reads hold it. */
export type LandJudgesV1=Readonly<{types:boolean;rust:boolean;tests:readonly string[]}>;
/** 🧾️ One merged file of a landing with what judged its merged text. */
export type LandJudgedMergeV1=LandMergedV1&Readonly<{judged:LandJudgesV1}>;

const SCRIPT=/\\.(?:ts|tsx|mts|cts|mjs|cjs|js)$/u,NAMED=3;

/** 🧑‍⚖️ What judged `path` in the run a snapshot describes. A gate counts when it passed and its recorded inputs name the file; the globs of a test (the folders beside it) are a guess about its reads and do not count, those of the Rust gate are the folders it compiles. */
export function landJudgesV1(path:string,snapshot:Pick<LandSnapshotV1,"inputs"|"rows">|undefined):LandJudgesV1{
 const passed=(id:string)=>snapshot?.rows.find(row=>row.id===id&&row.status==="passed"),names=(key:string):boolean=>snapshot?.inputs[key]?.includes(path)===true;
 const green=[...passed("tests")?.green??[]].filter(file=>names("test:"+file));
 return Object.freeze({types:SCRIPT.test(path)&&passed("typecheck")!==undefined&&names("typecheck"),rust:path.endsWith(".rs")&&passed("rust")!==undefined&&(snapshot!.inputs.rust??[]).some(input=>input!=="*"&&input!=="**"&&(input===path||input.includes("*")&&new Bun.Glob(input).match(path))),tests:Object.freeze([...new Set(green)].sort())});
}

/** 🧾️ The merged files with their judges, those nothing judged first. */
export function landJudgedV1(merged:readonly LandMergedV1[],snapshot:Pick<LandSnapshotV1,"inputs"|"rows">|undefined):readonly LandJudgedMergeV1[]{
 return Object.freeze(merged.map(row=>({...row,judged:landJudgesV1(row.path,snapshot)})).sort((left,right)=>Number(landHasJudgeV1(left.judged))-Number(landHasJudgeV1(right.judged))));
}

/** ❔️ Whether anything judged the file. */
export const landHasJudgeV1=(judged:LandJudgesV1):boolean=>judged.types||judged.rust||judged.tests.length>0;

/** 🗣️ One line per merged file: the ones nothing judged first, with the way to read them before they are live. */
export const landMergedLinesV1=(merged:readonly LandJudgedMergeV1[],language:LandLanguageV1):readonly string[]=>merged.map(({path,at,from,judged})=>{
 const source={path,time:at,from:from??landTextV1(language,"merged.unknown")};
 if(!landHasJudgeV1(judged))return landTextV1(language,"totals.merged-unjudged",source);
 const by=[...judged.types?[landTextV1(language,"merged.types")]:[],...judged.rust?[landTextV1(language,"merged.rust")]:[],...judged.tests.length?[landTextV1(language,"merged.tests",{count:judged.tests.length,files:judged.tests.slice(0,NAMED).join(", ")+(judged.tests.length>NAMED?", …":"")})]:[]];
 return landTextV1(language,"totals.merged",{...source,by:by.join("; ")});
});
'''
os.makedirs(T+'🧑‍⚖️judged/🧪️tests',exist_ok=True);open(T+'🧑‍⚖️judged/🟦️.ts','w',encoding='utf8').write(new)
edit('🔬️gates/🟦️.ts',
 ('unsteady?:readonly string[];omitted?:LandOmittedV1;unplaced?:LandOmittedV1}>;\n','unsteady?:readonly string[];green?:readonly string[];omitted?:LandOmittedV1;unplaced?:LandOmittedV1}>;\n'),
 (' const judge=async(outcome:LandTestOutcomeV1&Readonly<{unverified?:boolean}>,repeats:boolean):',' const judge=async(outcome:LandTestOutcomeV1&Readonly<{unverified?:boolean}>,repeats:boolean):Promise<LandTestOutcomeV1&Readonly<{unverified?:boolean;open:readonly string[]}>>=>{\n  const judged=await judgeOnce(outcome,repeats),steady=new Set(judged.unsteady??[]);\n  return {...judged,open:[...(outcome.failures??[]).map(row=>row.file).filter(file=>!steady.has(file)),...(outcome.notVerified??[]).map(row=>row.file),...(outcome.expired??[]).map(row=>row.file)]};\n };\n const judgeOnce=async(outcome:LandTestOutcomeV1&Readonly<{unverified?:boolean}>,repeats:boolean):'),
 ('const timed=async(id:LandGateIdV1,skip:LandTextKeyV1|undefined,work:()=>Promise<{passed:boolean;','const timed=async(id:LandGateIdV1,skip:LandTextKeyV1|undefined,work:()=>Promise<{passed:boolean;green?:readonly string[];'),
 ('thrown=false,outcome:{passed:boolean;','thrown=false,outcome:{passed:boolean;green?:readonly string[];'),
 ('  rows.push({id,status:outcome.unverified?','  const green=[...outcome.green??[],...id==="tests"&&input.scope!==undefined?(before?.green??[]).filter(file=>!input.scope!.stale.has("test:"+file)):[]];\n  rows.push({id,status:outcome.unverified?'),
 ('...outcome.unsteady?.length?{unsteady:outcome.unsteady}:{},...outcome.ran?','...outcome.unsteady?.length?{unsteady:outcome.unsteady}:{},...green.length?{green:[...new Set(green)].sort()}:{},...outcome.ran?'),
 ('Promise<Judged&Readonly<{kept?:readonly string[];omitted?','Promise<Judged&Readonly<{green:readonly string[];kept?:readonly string[];omitted?'),
 ('const judged:Judged[]=[],unplaced:string[]=[],begin','const judged:Judged[]=[],unplaced:string[]=[],green:string[]=[],begin'),
 ('judged.push(part);done+=parts[at]!.length;ran++;','judged.push(part);done+=parts[at]!.length;ran++;\n   if(part.passed)green.push(...parts[at]!.filter(file=>!part.open.includes(file)&&!unplaced.includes(file)));'),
 ('  return {...verdict,...kept.length?{kept}','  return {...verdict,green,...kept.length?{kept}'))
FL='🧭️flow/🟦️.ts'
edit(FL,
 ('import {landTakenBackGateV1} from "../🕰️taken-back/🟦️.ts";\n','import {landTakenBackGateV1} from "../🕰️taken-back/🟦️.ts";\nimport {landJudgedV1,landMergedLinesV1,type LandJudgedMergeV1} from "../🧑‍⚖️judged/🟦️.ts";\n'),
 ('merged?:readonly LandMergedV1[];drifted?','merged?:readonly LandJudgedMergeV1[];drifted?'),
 ('  const wave=request.options.wave??','  const judged=landJudgedV1([...merged.values()],memo),remarks=landRemarksV1(judged,drifted);\n  const wave=request.options.wave??'),
 ('...drifted?{note:landTextV1("en","totals.drifted",{count:drifted.count,paths:drifted.paths.join(", ")+(drifted.count>drifted.paths.length?", …":"")})}:{}}','...remarks===undefined?{}:{note:remarks}}'),
 ('...merged.size?{merged:[...merged.values()]}:{}','...judged.length?{merged:judged}:{}'),
 ('/** 🔎️ Whether a result document satisfies','/** 📝️ What the record of a landing says after its gates, in English: what judged every merged file, the unjudged first, and what it landed on unseen. */\nexport const landRemarksV1=(merged:readonly LandJudgedMergeV1[],drifted:LandResultV1["drifted"]):string|undefined=>[...landMergedLinesV1(merged,"en"),...drifted?[landTextV1("en","totals.drifted",{count:drifted.count,paths:drifted.paths.join(", ")+(drifted.count>drifted.paths.length?", …":"")})]:[]].join(". ")||undefined;\n\n/** 🔎️ Whether a result document satisfies'))
edit('🧺️batch/🟦️.ts',
 ('...drifted?{note:landTextV1("en","totals.drifted",{count:drifted.count,paths:drifted.paths.join(", ")+(drifted.count>drifted.paths.length?", …":"")})}:{}}','...remarks===undefined?{}:{note:remarks}}'),
 (' for(const row of applied){\n  landAppendLandingV1(',' for(const row of applied){\n  const judged=landJudgedV1(mergedOf.get(row.index)??[],snapshots.get(plan.kept.join("\\n"))),remarks=landRemarksV1(judged,drifted);\n  landAppendLandingV1('),
 ('...mergedOf.get(row.index)?.length?{merged:mergedOf.get(row.index)!}:{}','...judged.length?{merged:judged}:{}'))
s=open(T+'🧺️batch/🟦️.ts',encoding='utf8').read()
import re
m=re.search(r'import \{([^}]*)\} from "\.\./🧭️flow/🟦️\.ts";',s);assert m,'flow import'
s=s.replace(m[0],'import {landRemarksV1,'+m[1]+'} from "../🧭️flow/🟦️.ts";\nimport {landJudgedV1} from "../🧑‍⚖️judged/🟦️.ts";',1);open(T+'🧺️batch/🟦️.ts','w',encoding='utf8').write(s)
edit('⌨️command/🟦️.ts',
 ('import {landReleaseV1} from "../✋️hold/🟦️.ts";\n','import {landReleaseV1} from "../✋️hold/🟦️.ts";\nimport {landHasJudgeV1,landMergedLinesV1} from "../🧑‍⚖️judged/🟦️.ts";\n'),
 ('/** 🧾️ The last lines of a landing: what it landed on unseen, and every merged file with the time of live\'s other change and the landing it came from. */','/** 🧾️ The last lines of a landing: first every merged file nothing judged, then what it landed on unseen, then the other merged files with what judged them; each with the time of live\'s other change and the landing it came from. */'),
 (' return [...drifted?[text("totals.drifted"',' const lines=landMergedLinesV1(result.merged??[],language),unjudged=(result.merged??[]).filter(row=>!landHasJudgeV1(row.judged)).length;\n return [...lines.slice(0,unjudged),...drifted?[text("totals.drifted"'),
 (',...(result.merged??[]).map(row=>text("totals.merged",{path:row.path,time:row.at,from:row.from??text("merged.unknown")}))]',',...lines.slice(unjudged)]'))
p=T+'📖️texts/🔣️.json';s=open(p,encoding='utf8').read();d=json.loads(s);m=d.get('messages',d)
m['totals.merged']={"en":"Merged: {path} (the other change on live: {time}, from {from}); judged by {by}","de":"Zusammengeführt: {path} (die andere Änderung auf Live: {time}, aus {from}); geprüft durch {by}"}
add={'totals.merged-unjudged':{"en":"NOTHING JUDGED THIS MERGED TEXT: {path} (the other change on live: {time}, from {from}). Read it now; next time use --hold to read it before it is live","de":"NICHTS HAT DIESEN ZUSAMMENGEFÜHRTEN TEXT GEPRÜFT: {path} (die andere Änderung auf Live: {time}, aus {from}). Jetzt lesen; nächstes Mal mit --hold lesen, bevor er live ist"},'merged.types':{"en":"the type check","de":"die Typprüfung"},'merged.rust':{"en":"the Rust gate","de":"die Rust-Prüfung"},'merged.tests':{"en":"{count} green test file(s): {files}","de":"{count} grüne Testdatei(en): {files}"}}
out={}
for k,v in m.items():
    out[k]=v
    if k=='totals.merged':out['totals.merged-unjudged']=add['totals.merged-unjudged']
    if k=='merged.unknown':
        for x in ('merged.types','merged.rust','merged.tests'):out[x]=add[x]
if 'messages' in d:d['messages']=out
else:d=out
indent=2 if s.split('\n')[1].startswith('  "') and not s.split('\n')[1].startswith('   ') else 1
open(p,'w',encoding='utf8').write(json.dumps(d,ensure_ascii=False,indent=indent)+('\n' if s.endswith('\n') else ''))
edit('🧬️schema/🔣️.json',
 ('        "unsteady": {"description": "Test files that were red once','        "green": {"description": "The test files that ran and were green in this gate; a red the live tree has too, a file that did not run and one that gave no answer are not among them.", "type": "array", "minItems": 1, "items": {"type": "string", "minLength": 1}},\n        "unsteady": {"description": "Test files that were red once'),
 ('"required": ["path", "at", "from"], "properties": {"path": {"$ref": "#/definitions/Path"}, "at": {"type": "string"}, "from": {"type": ["string", "null"]}}','"required": ["path", "at", "from", "judged"], "properties": {"path": {"$ref": "#/definitions/Path"}, "at": {"type": "string"}, "from": {"type": ["string", "null"]}, "judged": {"description": "What judged the merged text: a passed gate whose recorded inputs name the file. Nothing true and no test: nothing judged it.", "type": "object", "additionalProperties": false, "required": ["types", "rust", "tests"], "properties": {"types": {"type": "boolean"}, "rust": {"type": "boolean"}, "tests": {"type": "array", "items": {"type": "string", "minLength": 1}}}}}'))
json.loads(open(T+'🧬️schema/🔣️.json',encoding='utf8').read())
edit('🧪️tests/🤝️beside/🟦️.ts',('gates:{...limits.gates,affected:false}} as LandPolicyV1;','gates:{...limits.gates,affected:false}} as unknown as LandPolicyV1;'))
M=json.load(open(S+'stage.json'))
for f in ('🧑‍⚖️judged/🟦️.ts','🧑‍⚖️judged/🧪️tests/🟦️.ts','🧑‍⚖️judged/🧪️tests/🔣️.json','🧪️tests/🎬️end-to-end/🟦️.ts','🧪️tests/🎬️end-to-end/👶️land.ts'):M['bases'].setdefault(L+f,None)
json.dump(M,open(S+'stage.json','w'),ensure_ascii=False,indent=2)
print('ok')
