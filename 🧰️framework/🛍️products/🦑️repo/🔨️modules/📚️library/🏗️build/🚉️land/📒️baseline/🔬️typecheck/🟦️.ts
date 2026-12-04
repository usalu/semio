import {createHash} from "node:crypto";
import {existsSync,readFileSync,realpathSync} from "node:fs";
import {join,relative,sep} from "node:path";
import {machinePathV1} from "../../../../../../../../🔨️modules/🏃️process/🏗️build/🏠️machine-state/🟦️.ts";
import {detectVerdictToolchainV1,importClosureOfFileV1} from "../../../🔁️verdict-reuse/🟦️.ts";
import {readTypecheckPolicyV1} from "../../../🔬️typecheck/🟦️.ts";
import {typecheckTextV1} from "../../../🔬️typecheck/📖️texts/🟦️.ts";
import {LAND_BASELINE_POLICY_V1,landBaselineLedgerNameV1,landBaselineLedgerPathV1,landBaselineReadV1,landBaselineTextV1,landBaselineWriteV1,type LandBaselineLanguageV1,type LandBaselineLedgerV1,type LandBaselinePolicyV1,type LandBaselineTypecheckRedV1} from "../🟦️.ts";

export type LandTypecheckDiagnosticV1=Readonly<{file:string;line:number;column:number;code:string;message:string}>;
export type LandTypecheckKnownV1=Readonly<{code:string;message:string;anchor?:string}>;
export type LandTypecheckVerdictV1="unknown"|"new"|"live-red";
export type LandTypecheckParsedV1=Readonly<{rows:readonly LandTypecheckDiagnosticV1[];errors:number;drift:number}>;
export type LandTypecheckLiveRowV1=Readonly<{file:string;status:"passed"|"failed"|"unknown";diagnostics:readonly LandTypecheckKnownV1[];reason?:string;cached:boolean}>;
export type LandTypecheckBaselinePortV1=(request:Readonly<{files:readonly string[];language:LandBaselineLanguageV1;notice?:(line:string)=>void;signal?:AbortSignal}>)=>Promise<readonly LandTypecheckLiveRowV1[]>;
export type LandTypecheckRunV1=(request:Readonly<{root:string;files:readonly string[];language:LandBaselineLanguageV1;signal?:AbortSignal}>)=>Promise<Readonly<{passed:boolean;lines:readonly string[]}>>;
export type LandTypecheckBaselineSetupV1=Readonly<{root:string;run:LandTypecheckRunV1;now?:()=>number;policy?:LandBaselinePolicyV1}>;
export type LandTypecheckSplitV1=Readonly<{passed:boolean;lines:readonly string[];warnings:readonly string[];preexisting:readonly string[]}>;
type RowV1=Readonly<{file:string;key:string;diagnostics:readonly LandTypecheckKnownV1[];at:number}>;
type MeasureV1=Readonly<{status:"passed"|"failed"|"unknown";diagnostics:readonly LandTypecheckKnownV1[];reason?:string}>;

const LANGUAGES=["en","de"] as const;
const SHAPES:Readonly<Record<string,string>>={file:".+?",line:"\\d+",column:"\\d+",code:"TS\\d+",message:".*",errors:"\\d+",drift:"\\d+",files:"\\d+",importers:"\\d+",elsewhere:"\\d+",seconds:"[\\d.]+"};
const NAMES={"row.error":["file","line","column","code","message"],"totals.failed":["errors","drift","files","importers","elsewhere","seconds"],"totals.passed":["files","importers","elsewhere","seconds"]} as const;
const mark=(name:string):string=>`\u0001${name}\u0001`;
const compile=(language:"en"|"de",key:keyof typeof NAMES):RegExp=>{
 const names=NAMES[key],rendered=typecheckTextV1(language,key,Object.fromEntries(names.map(name=>[name,mark(name)]))).replace(/[.*+?^${}()|[\]\\]/gu,"\\$&");
 return new RegExp("^"+names.reduce((pattern,name)=>pattern.replace(mark(name),`(?<${name}>${SHAPES[name]})`),rendered)+"$","u");
};
const PATTERNS=Object.fromEntries(LANGUAGES.map(language=>[language,{row:compile(language,"row.error"),failed:compile(language,"totals.failed"),passed:compile(language,"totals.passed")}] as const));

/** 🧾️ Reads the rendered result of `repo typecheck` (either language, as the local run prints it or as the tail a worker returns): the error rows, and the totals line with the error and drift counts. `undefined` when the totals line is missing (a cut tail, a refusal), so the result is never taken for complete. */
export function landTypecheckParseV1(lines:readonly string[]):LandTypecheckParsedV1|undefined{
 const rows:LandTypecheckDiagnosticV1[]=[];let totals:Readonly<{errors:number;drift:number}>|undefined;
 for(const raw of lines){
  const line=raw.trim();
  for(const language of LANGUAGES){
   const patterns=PATTERNS[language]!,row=patterns.row.exec(line)?.groups,failed=patterns.failed.exec(line)?.groups;
   if(row!==undefined){rows.push({file:row.file!,line:Number(row.line),column:Number(row.column),code:row.code!,message:row.message!});break;}
   if(failed!==undefined){totals={errors:Number(failed.errors),drift:Number(failed.drift)};break;}
   if(patterns.passed.test(line)){totals={errors:0,drift:0};break;}
  }
 }
 return totals===undefined?undefined:{rows,...totals};
}

/** 🧼️ The message of a diagnostic without what moves between runs: the checkout roots (the overlay and the live tree), the `:line:column` of a file mentioned in a related location, and the whitespace. */
export function landTypecheckNormalizeV1(message:string,roots:readonly string[]=[]):string{
 return roots.reduce((text,root)=>text.split(root).join(""),message).replace(/(\.(?:d\.ts|[cm]?[jt]sx?)):\d+(?::\d+)?/gu,"$1").replace(/\s+/gu," ").trim();
}

/** ⚓️ The anchor of a diagnostic: the content of the line it is reported at, whitespace collapsed and cut at 400 characters, so it survives a line shift, an edit elsewhere in the file and a changed message, and changes when the stage edits that very line. `undefined` when the line cannot be read or is blank (the identity then falls back to the normalized message). */
export function landTypecheckAnchorV1(source:string|undefined,line:number):string|undefined{
 if(source===undefined||!Number.isInteger(line)||line<1)return undefined;
 const text=source.split(/\r\n|\r|\n/u)[line-1]?.replace(/\s+/gu," ").trim();
 return text===undefined||text.length===0?undefined:text.slice(0,400);
}

/** 🔑️ What identifies a diagnostic across runs: its file, code and anchor, never its line and never its message (the message only prints the types around the error and moves when an added field or a reordered union changes them); `message` is the identity only when no anchor is known. */
export const landTypecheckKeyV1=(file:string,code:string,anchor:string|undefined,message:string,roots:readonly string[]=[]):string=>`${file}\n${code}\n${anchor===undefined?"~"+landTypecheckNormalizeV1(message,roots):"@"+anchor}`;

/** ⚖️ The verdict on each error row of a stage run, in order, by the identity of the diagnostic alone (file, code, anchor; a file the stage touches or an importer of a changed declaration is judged like any other, and an error on a line the stage edited has another anchor, so it is the stage's): `unknown` when the live tree gave no verdict for the file (`null`), `live-red` when the live file has the same diagnostic (every live diagnostic excuses at most one row, so a second copy is new), else `new`. */
export function landTypecheckClassifyV1(input:Readonly<{rows:readonly Readonly<{file:string;code:string;message:string;anchor?:string}>[];live:Readonly<Record<string,readonly LandTypecheckKnownV1[]|null>>;roots?:readonly string[]}>):readonly LandTypecheckVerdictV1[]{
 const roots=input.roots??[],left=new Map<string,Map<string,number>>();
 for(const [file,known] of Object.entries(input.live)){
  if(known===null)continue;
  const counts=new Map<string,number>();
  for(const row of known){const key=landTypecheckKeyV1(file,row.code,row.anchor,row.message,roots);counts.set(key,(counts.get(key)??0)+1);}
  left.set(file,counts);
 }
 return input.rows.map((row):LandTypecheckVerdictV1=>{
  const counts=left.get(row.file),key=landTypecheckKeyV1(row.file,row.code,row.anchor,row.message,roots),count=counts?.get(key)??0;
  if(counts===undefined)return "unknown";
  if(count===0)return "new";
  counts.set(key,count-1);
  return "live-red";
 });
}

const sourceOf=(root:string,file:string):string|undefined=>{try{return readFileSync(join(root,file),"utf8");}catch{return undefined;}};

/** ✂️ Splits the error rows of a failed type check of the overlay into the errors the stage causes (refused, each row with a bilingual reason) and the errors the live tree has too, in any file (warned, one line per file, recorded in the ledger by the port): the stage passes when it introduces no diagnostic, compared per file, code and the anchor of the line (`landTypecheckAnchorV1`). `undefined` when the result cannot be read completely (no totals line, a cut tail, declaration drift, a row count that differs from the error count): then nothing is excused and the gate keeps its refusal. The live verdict of a file comes from `port` once per live revision of the file's inputs. */
export async function landTypecheckSplitV1(input:Readonly<{lines:readonly string[];root:string;overlay:string;port:LandTypecheckBaselinePortV1;language:LandBaselineLanguageV1;notice?:(line:string)=>void;signal?:AbortSignal}>):Promise<LandTypecheckSplitV1|undefined>{
 const parsed=landTypecheckParseV1(input.lines);
 if(parsed===undefined||parsed.drift>0||parsed.errors===0||parsed.rows.length!==parsed.errors)return undefined;
 const text=(key:string,values:Readonly<Record<string,string|number>>={})=>landBaselineTextV1(input.language,key,values),asked=[...new Set(parsed.rows.map(row=>row.file))].sort();
 let live:readonly LandTypecheckLiveRowV1[]=[];
 if(asked.length)try{live=await input.port({files:asked,language:input.language,...input.notice?{notice:input.notice}:{},...input.signal?{signal:input.signal}:{}});}
 catch(error){if(input.signal?.aborted)throw error;live=asked.map(file=>({file,status:"unknown" as const,diagnostics:[],reason:text("typecheck.unknown.incomplete")+": "+String((error as Error)?.message??error).slice(0,200),cached:false}));}
 const known=Object.fromEntries(asked.map(file=>{const row=live.find(found=>found.file===file);return [file,row===undefined||row.status==="unknown"?null:row.diagnostics] as const;}));
 const roots=[...new Set([input.overlay,realpathSync(input.overlay),input.root,realpathSync(input.root)])],sources=new Map(asked.map(file=>[file,sourceOf(input.overlay,file)] as const)),anchored=parsed.rows.map(row=>({...row,anchor:landTypecheckAnchorV1(sources.get(row.file),row.line)})),verdicts=landTypecheckClassifyV1({rows:anchored,live:known,roots});
 const refused:string[]=[],excused=new Map<string,string[]>();
 parsed.rows.forEach((row,index)=>{
  const verdict=verdicts[index]!;
  if(verdict==="live-red"){excused.set(row.file,[...excused.get(row.file)??[],row.code]);return;}
  const reason=verdict==="unknown"?text("typecheck.refused.unknown",{reason:live.find(found=>found.file===row.file)?.reason??text("typecheck.unknown.incomplete")}):text("typecheck.refused.new");
  refused.push(typecheckTextV1(input.language,"row.error",{file:row.file,line:row.line,column:row.column,code:row.code,message:row.message})+reason);
 });
 const ledger=landBaselineLedgerNameV1(),warnings=[...excused].map(([file,codes])=>text("typecheck.live-red",{file,count:codes.length,codes:[...new Set(codes)].join(", "),ledger}));
 return {passed:refused.length===0,lines:[...refused,...warnings],warnings,preexisting:[...excused.keys()]};
}

const sha=(value:string|Uint8Array):string=>createHash("sha256").update(value).digest("hex");

/** 🗝️ The fingerprint of the type-check inputs of one file on the live checkout: its content, the content of its whole import closure, what it imports from outside the checkout, the compiler configurations and the toolchain. `undefined` when the file is missing or its closure is too large (`maximumClosureFiles` of the verdict reuse), so no verdict of it is ever cached; the baseline still measures an existing file of that kind on the live tree, bounded by `typecheckUncachedMaximumFiles` per request. */
export function landTypecheckLiveKeyV1(root:string,file:string,toolchain:Readonly<Record<string,string>>=detectVerdictToolchainV1(root)):string|undefined{
 const full=join(root,file);
 if(!existsSync(full))return undefined;
 try{
  const closure=importClosureOfFileV1(full,root);
  if(closure.truncated)return undefined;
  const rules=readTypecheckPolicyV1(),configurations=[...new Set([...rules.projects.map(project=>project.tsconfig),rules.fallback.tsconfig])].sort().map(path=>[path,existsSync(join(root,path))?sha(readFileSync(join(root,path))):""]);
  const entries=closure.files.map(path=>[relative(root,path).split(sep).join("/"),sha(readFileSync(path))] as const).sort((left,right)=>left[0]<right[0]?-1:left[0]>right[0]?1:0);
  return sha(JSON.stringify({version:1,file,own:sha(readFileSync(full)),closure:entries,unresolved:[...closure.unresolved].sort(),externals:[...closure.externals].sort(),configurations,toolchain}));
 }catch{return undefined;}
}

/** 🧮️ The files whose diagnostics on the live tree are computed now: every file without a current verdict that has a fingerprint, and the first `limit` existing files without one (their closure is too large to digest; they are measured but never cached); a file the live tree does not have is never measured, every error in it is the stage's. */
export function landTypecheckMeasureV1(input:Readonly<{files:readonly Readonly<{file:string;cached:boolean;keyed:boolean;exists:boolean}>[];limit:number}>):readonly string[]{
 let unkeyed=0;
 return input.files.filter(row=>{
  if(row.cached)return false;
  if(row.keyed)return true;
  if(!row.exists||unkeyed>=input.limit)return false;
  unkeyed++;return true;
 }).map(row=>row.file);
}

const storable=(rows:readonly LandTypecheckKnownV1[],policy:LandBaselinePolicyV1):boolean=>rows.length<=policy.maximumDiagnostics&&rows.every(row=>row.message.length>0&&row.message.length<=policy.maximumMessageCharacters);
const verdictsPath=(root:string,policy:LandBaselinePolicyV1):string=>join(machinePathV1(root,...policy.directory),policy.typecheckVerdictsFile);

/** 📒️ Brings the typecheck part of the ledger of the live reds up to date from the stored verdicts: a file with diagnostics is a live red as long as its fingerprint on the live tree is unchanged; `since` stays from the first time it was seen red. The reds of the test files in the same document stay as they are. */
export function landTypecheckLedgerV1(root:string,now:number,policy:LandBaselinePolicyV1=LAND_BASELINE_POLICY_V1):LandBaselineLedgerV1{
 const rows=landBaselineReadV1<{rows:readonly RowV1[]}>(verdictsPath(root,policy),"TypecheckVerdicts")?.rows??[],path=landBaselineLedgerPathV1(root,policy),previous=landBaselineReadV1<LandBaselineLedgerV1>(path,"Ledger"),toolchain=detectVerdictToolchainV1(root);
 const typecheck=rows.filter(row=>row.diagnostics.length>0&&landTypecheckLiveKeyV1(root,row.file,toolchain)===row.key).map(row=>({file:row.file,key:row.key,diagnostics:row.diagnostics,since:previous?.typecheck?.find(red=>red.file===row.file)?.since??row.at,checkedAt:row.at})).sort((left,right)=>left.file<right.file?-1:left.file>right.file?1:0);
 const ledger:LandBaselineLedgerV1={version:1,at:now,reds:previous?.reds??[],typecheck};
 landBaselineWriteV1(path,ledger);
 return ledger;
}

/** 📋️ The files with type errors on the live tree as the ledger records them, each only while its fingerprint on the live tree is unchanged; nothing is written. */
export function landTypecheckCurrentV1(root:string,policy:LandBaselinePolicyV1=LAND_BASELINE_POLICY_V1):readonly LandBaselineTypecheckRedV1[]{
 const toolchain=detectVerdictToolchainV1(root);
 return (landBaselineReadV1<LandBaselineLedgerV1>(landBaselineLedgerPathV1(root,policy),"Ledger")?.typecheck??[]).filter(red=>landTypecheckLiveKeyV1(root,red.file,toolchain)===red.key);
}

function interpret(root:string,files:readonly string[],answer:Readonly<{passed:boolean;lines:readonly string[]}>,language:LandBaselineLanguageV1,policy:LandBaselinePolicyV1):Map<string,MeasureV1>{
 const parsed=landTypecheckParseV1(answer.lines),reason=landBaselineTextV1(language,"typecheck.unknown.incomplete");
 if(parsed===undefined||parsed.drift>0||parsed.rows.length!==parsed.errors||answer.passed!==(parsed.errors===0))return new Map(files.map(file=>[file,{status:"unknown",diagnostics:[],reason}]));
 return new Map(files.map(file=>{
  const source=sourceOf(root,file),diagnostics=parsed.rows.filter(row=>row.file===file).map(row=>{const anchor=landTypecheckAnchorV1(source,row.line);return {code:row.code,message:row.message,...anchor===undefined?{}:{anchor}};});
  return [file,storable(diagnostics,policy)?{status:diagnostics.length?"failed":"passed",diagnostics}:{status:"unknown",diagnostics:[],reason}] as const;
 }));
}

/** ⚙️ The default live baseline of the type check: for each file with an error the stage run reports, the diagnostics of the file on the live tree without the stage, cached by the fingerprint of its inputs on the live checkout (`landTypecheckLiveKeyV1`), so they are computed once per live revision of those inputs. The files without a current verdict are checked together in one run of `run` on the live tree (no importers); a run that gave no complete result is `unknown`, never cached. Every definite verdict is stored beside the verdicts of the tests and the typecheck part of the ledger of the live reds is rewritten. */
export function landTypecheckBaselineV1(setup:LandTypecheckBaselineSetupV1):LandTypecheckBaselinePortV1{
 const policy=setup.policy??LAND_BASELINE_POLICY_V1,now=setup.now??Date.now,root=setup.root,path=verdictsPath(root,policy);
 return async request=>{
  const at=now(),toolchain=detectVerdictToolchainV1(root),keys=new Map(request.files.map(file=>[file,landTypecheckLiveKeyV1(root,file,toolchain)] as const)),stored=landBaselineReadV1<{rows:readonly RowV1[]}>(path,"TypecheckVerdicts")?.rows??[];
  const hit=(file:string):RowV1|undefined=>{const key=keys.get(file);return key===undefined?undefined:stored.find(row=>row.file===file&&row.key===key&&at-row.at<=policy.typecheckMaximumAgeMs);};
  const missing=landTypecheckMeasureV1({files:request.files.map(file=>({file,cached:hit(file)!==undefined,keyed:keys.get(file)!==undefined,exists:existsSync(join(root,file))})),limit:policy.typecheckUncachedMaximumFiles}),measured=new Map<string,MeasureV1>(),fresh:RowV1[]=[];
  if(missing.length){
   request.notice?.(landBaselineTextV1(request.language,"typecheck.progress",{count:missing.length,cached:request.files.length-missing.length}));
   try{for(const [file,row] of interpret(root,missing,await setup.run({root,files:missing,language:request.language,...request.signal?{signal:request.signal}:{}}),request.language,policy))measured.set(file,row);}
   catch(error){
    if(request.signal?.aborted)throw error;
    const reason=landBaselineTextV1(request.language,"unknown.fault",{detail:String((error as Error)?.message??error).slice(0,200)});
    for(const file of missing)measured.set(file,{status:"unknown",diagnostics:[],reason});
   }
   for(const [file,row] of measured){const key=keys.get(file);if(key!==undefined&&row.status!=="unknown")fresh.push({file,key,diagnostics:row.diagnostics,at});}
  }
  if(fresh.length){
   const replaced=new Set(fresh.map(row=>row.file)),kept=stored.filter(row=>!replaced.has(row.file)&&at-row.at<=policy.typecheckMaximumAgeMs);
   landBaselineWriteV1(path,{version:1,rows:[...kept,...fresh].sort((left,right)=>right.at-left.at).slice(0,policy.maximumRows)});
   landTypecheckLedgerV1(root,at,policy);
  }
  return request.files.map((file):LandTypecheckLiveRowV1=>{
   const row=hit(file);
   if(row!==undefined)return {file,status:row.diagnostics.length?"failed":"passed",diagnostics:row.diagnostics,cached:true};
   const found=measured.get(file)??{status:"unknown" as const,diagnostics:[],reason:landBaselineTextV1(request.language,"typecheck.unknown.key")};
   return {file,status:found.status,diagnostics:found.diagnostics,...found.reason===undefined?{}:{reason:found.reason},cached:false};
  });
 };
}
