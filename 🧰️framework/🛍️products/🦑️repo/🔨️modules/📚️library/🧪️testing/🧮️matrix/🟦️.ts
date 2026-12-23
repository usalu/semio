import {bindCatalogV1,textV1} from "../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🏗️build/🗣️language/📖️catalog/🟦️.ts";
import {validateJsonSchemaSubset} from "../../../../../../🔨️modules/🧬️schema/✅️validator/📦️packages/🟦️typescript/🟦️.ts";
import {accessibleInstallScriptV1,describeAccessibleTargetV1,type AccessibleTargetV1} from "../♿️accessible/🟦️.ts";
import {browserLaunchOptionsV1,launchBrowserV1} from "../🌐️browser/🟦️.ts";
import {collectLabelReferencesV1,resolveLabelV1,type LabelCataloguesV1} from "../🏷️labels/🟦️.ts";
import {MOUNT_POLICY_V1,MountRefusalV1,parseMountPlanV1,runMountPlanV1,type MountReceiptV1,type MountStepV1} from "../🏔️mount/🟦️.ts";
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import texts from "./📖️texts/🔣️.json" with {type:"json"};
import {sleepUnlessAborted} from "../../../../../../🔨️modules/⏳️async/📦️packages/🟦️typescript/🔔️event-wait/🟦️.ts";

/** 📐️ The closed policy of every matrix.
 * @see ./🧬️schema/🔣️.json */
export const MATRIX_POLICY_V1=schema.definitions.Policy.const;

/** 📖️ The English and German texts of matrix verdicts.
 * @see ./📖️texts/🔣️.json */
export const MATRIX_TEXTS_V1=bindCatalogV1("matrix",texts);

/** 🌍️ A language of the matrix; every name exists in both. */
export type MatrixLanguageV1="en"|"de";
/** 🔤️ A text in English and German. */
export type MatrixLocalizedV1=Readonly<{en:string;de:string}>;
/** 🎯️ An element by role and its stable schema id, the key of the row it is (`rowKey`) and/or the label it shows, a reference into the product's text catalogue.
 * @see ../🏷️labels/🟦️.ts */
export type MatrixTargetV1=Readonly<{role:string;id?:string;rowKey?:string;name?:string;exact?:boolean;pattern?:string;nth?:number;within?:MatrixTargetV1}>;
/** 🌍️ One run of a matrix: its language and the product catalogues its label references read from. */
export type MatrixRunV1=Readonly<{language:MatrixLanguageV1;labels:LabelCataloguesV1;verifyDownload?:MatrixDownloadVerifierV1;verify?:Readonly<Record<string,MatrixVerifierV1>>}>;
/** 🔬️ What an `expect` step requires of its target. */
export type MatrixStateV1=Readonly<{visible?:boolean;count?:number;pressed?:string;selected?:string;expanded?:string;checked?:string;disabled?:boolean;busy?:string;value?:string;text?:string}>;
/** 🪜️ One step of a row. */
export type MatrixStepV1=Readonly<{do:"click";target:MatrixTargetV1}|{do:"press";target:MatrixTargetV1;key:string;times?:number}|{do:"fill";target:MatrixTargetV1;text:MatrixLocalizedV1}|{do:"expect";target:MatrixTargetV1;state:MatrixStateV1}|{do:"download";target:MatrixTargetV1;key:string;extension:string;minBytes?:number}|{do:"upload";target:MatrixTargetV1;key:string;filename:string;content:string}|{do:"verify";id:string}>;
/** 📋️ One row: what a user does in order; `budgetMs` is the deadline of each step. */
export type MatrixRowV1=Readonly<{id:string;description:MatrixLocalizedV1;budgetMs:number;steps:readonly MatrixStepV1[]}>;
/** 🧮️ A whole matrix: the app, its mount phases and landmarks, and its rows. */
export type MatrixV1=Readonly<{$schema:string;version:1;app:string;mount:Readonly<{phases:readonly Readonly<{id:string;budgetMs:number}>[];landmarks:readonly MatrixTargetV1[]}>;rows:readonly MatrixRowV1[]}>;

/** 👁️ The observable ARIA state of one located element. */
export type MatrixObservedV1=Readonly<{pressed:string|null;selected:string|null;expanded:string|null;checked:string|null;disabled:boolean;busy:string|null;value:string;text:string}>;

/** 📥️ One file the page offered for download, with its content retained only for an opted-in verifier. */
export type MatrixDownloadV1=Readonly<{filename:string;bytes:number;content?:Uint8Array}>;
/** 🔍️ Checks the bounded payload of a download that passed the matrix's filename and size requirements. */
export type MatrixDownloadVerifierV1=(file:Readonly<{filename:string;content:Uint8Array}>,signal:AbortSignal)=>void|Promise<void>;

/** 🔎️ Checks an observation on the mounted page. Throwing describes the unmet expectation until it passes or the step expires. */
export type MatrixVerifierV1=(page:MatrixPageV1,signal:AbortSignal)=>void|Promise<void>;

/** 🖥️ The page a row drives; implemented over Playwright by `openMatrixPageV1`, replaceable in tests. Every locator is a role and a name. */
export interface MatrixPageV1{
 goto(path:string,signal:AbortSignal):Promise<void>;
 count(target:AccessibleTargetV1):Promise<number>;
 act(target:AccessibleTargetV1,action:Readonly<{kind:"click"}|{kind:"press";key:string}|{kind:"fill";text:string}>,signal:AbortSignal):Promise<void>;
 read(target:AccessibleTargetV1):Promise<MatrixObservedV1>;
 download(target:AccessibleTargetV1,key:string,signal:AbortSignal,captureBytes?:boolean):Promise<MatrixDownloadV1>;
 upload(target:AccessibleTargetV1,key:string,file:Readonly<{filename:string;content:string}>,signal:AbortSignal):Promise<void>;
 probe<T>(expression:string):Promise<T>;
 faults():readonly string[];
 close():Promise<void>;
}

const patterns=(value:unknown):string[]=>Array.isArray(value)?value.flatMap(patterns):value!==null&&typeof value==="object"?Object.entries(value).flatMap(([key,item])=>key==="pattern"&&typeof item==="string"?[item]:patterns(item)):[];
const invalidPattern=(value:unknown):string|undefined=>patterns(value).find(source=>{try{new RegExp(source,"u");return false;}catch{return true;}});

/** 🛂️ Validates a matrix against its schema and requires unique row ids, patterns that compile and rows whose steps fit the mount budget (`budgetMs` is the deadline of every step, and the steps are the phases of one mount plan); throws one bilingual reason.
 * @see ../🏔️mount/🧬️schema/🔣️.json */
export function parseMatrixV1(value:unknown):MatrixV1{
 const errors=validateJsonSchemaSubset({$ref:"#/definitions/Matrix"},value,schema as never),matrix=value as MatrixV1;
 const over=errors.length>0?undefined:matrix.rows.find(row=>row.budgetMs*row.steps.length>MOUNT_POLICY_V1.maximumTotalMs),bad=errors.length>0?undefined:invalidPattern(matrix);
 const problem=errors.length>0?String(errors[0]):new Set(matrix.rows.map(row=>row.id)).size!==matrix.rows.length?"duplicate row id":bad!==undefined?`invalid pattern ${bad}`:over!==undefined?`row ${over.id} needs ${over.budgetMs*over.steps.length} ms of ${MOUNT_POLICY_V1.maximumTotalMs} ms`:undefined;
 if(problem!==undefined)throw Error(both("matrix.invalid",{detail:problem.slice(0,400)}));
 return matrix;
}

/** 🌐️ A target in the language of a run, as the resolver takes it: its label reference read from the product catalogue. */
export function localizeTargetV1(target:MatrixTargetV1,run:MatrixRunV1):AccessibleTargetV1{
 return {role:target.role,...target.id===undefined?{}:{id:target.id},...target.rowKey===undefined?{}:{rowKey:target.rowKey},...target.name===undefined?{}:{name:resolveLabelV1(run.labels,target.name,run.language)},...target.exact===undefined?{}:{exact:target.exact},...target.pattern===undefined?{}:{pattern:target.pattern},...target.nth===undefined?{}:{nth:target.nth},...target.within===undefined?{}:{within:localizeTargetV1(target.within,run)}};
}

/** 🏷️ Resolves every label reference of a matrix in both languages before any browser starts, so a catalogue rename or a stale reference refuses the whole matrix at once with the reference and its place. */
export function admitMatrixLabelsV1(matrix:MatrixV1,labels:LabelCataloguesV1):Readonly<Record<string,Readonly<Record<MatrixLanguageV1,string>>>>{
 return Object.fromEntries(collectLabelReferencesV1({mount:matrix.mount,rows:matrix.rows.map(row=>row.steps)}).map(reference=>[reference,{en:resolveLabelV1(labels,reference,"en"),de:resolveLabelV1(labels,reference,"de")}]));
}

/** 🗺️ The step plan of one row: one phase per step, each with the row's step deadline.
 * @see ../🏔️mount/🟦️.ts */
export function matrixRowPlanV1(matrix:MatrixV1,row:MatrixRowV1){
 return parseMountPlanV1({version:1,app:matrix.app,phases:row.steps.map((step,index)=>({id:`step-${index+1}-${step.do}`,budgetMs:row.budgetMs}))});
}

/** 🏔️ Mounts the matrix app in one language: the app's own phases (`steps`, a domain extension) plus the generic `landmarks` phase, which requires every landmark of the matrix to be visible by role and name.
 * @see ../🏔️mount/🟦️.ts */
export function mountMatrixV1(matrix:MatrixV1,run:MatrixRunV1,page:MatrixPageV1,steps:Readonly<Record<string,MountStepV1<MatrixPageV1>>>,options:Parameters<typeof runMountPlanV1>[3]={}):Promise<MountReceiptV1>{
 const plan=parseMountPlanV1({version:1,app:matrix.app,phases:matrix.mount.phases});
 const landmarks:MountStepV1<MatrixPageV1>=async(port,signal)=>{for(const landmark of matrix.mount.landmarks)await settle(port,signal,async()=>{await single(port,localizeTargetV1(landmark,run),false);});};
 return runMountPlanV1(plan,{...steps,...plan.phases.some(phase=>phase.id==="landmarks")?{landmarks}:{}},page,options);
}

/** 🧮️ Runs one row fail-fast in one language on a mounted page: every step polls until it holds or its deadline ends, page faults refuse the step, the first failing step ends the row with its reason in English and German. */
export function runMatrixRowV1(matrix:MatrixV1,rowId:string,run:MatrixRunV1,page:MatrixPageV1,options:Parameters<typeof runMountPlanV1>[3]={}):Promise<MountReceiptV1>{
 const row=matrix.rows.find(candidate=>candidate.id===rowId);
 if(row===undefined)throw Error(both("matrix.row",{app:matrix.app,row:rowId}));
 const plan=matrixRowPlanV1(matrix,row);
 const steps=Object.fromEntries(row.steps.map((step,index)=>[plan.phases[index]!.id,(port:MatrixPageV1,signal:AbortSignal)=>runStep(port,step,run,signal)]));
 return runMountPlanV1(plan,steps,page,options);
}

/** 🎭️ Opens one browser page in one language (`en-US` or `de-DE`) on `origin`: installs the in-repo resolver before any page script, collects page errors, console errors, refused inputs and HTTP errors as faults, and locates every target twice — in-repo and with Playwright `getByRole` — refusing the step when they disagree. */
export async function openMatrixPageV1(input:Readonly<{origin:string;language:MatrixLanguageV1;viewport?:Readonly<{width:number;height:number}>}>):Promise<MatrixPageV1>{
 const browser=await launchBrowserV1(browserLaunchOptionsV1());
 try{
  const context=await browser.newContext({locale:MATRIX_POLICY_V1.browserLocales[input.language],viewport:input.viewport??{width:1600,height:1000}}),page=await context.newPage(),faults:string[]=[];
  await context.addInitScript(accessibleInstallScriptV1());
  page.on("pageerror",error=>faults.push(`pageerror ${error.message}`));
  page.on("console",message=>{if(message.type()==="error")faults.push(`console ${message.text()}`);else if(/^input #\d+ .* refused: /u.test(message.text()))faults.push(`refused ${message.text()}`);});
  page.on("response",response=>{if(response.status()>=400)faults.push(`http ${response.status()} ${response.url()}`);});
  const handles=(target:AccessibleTargetV1)=>page.evaluateHandle(value=>(window as unknown as {__semioAccessibleV1:{queryAll(root:ParentNode,target:unknown):Element[]}}).__semioAccessibleV1.queryAll(document,value),target);
  const theirs=(target:AccessibleTargetV1):import("playwright").Locator=>{const scope=target.within===undefined?page:theirs(target.within);const role=target.role as never,byName=scope.getByRole(role,target.name===undefined?{}:{name:target.name,exact:target.exact!==false}),named=target.pattern===undefined?byName:byName.and(scope.getByRole(role,{name:new RegExp(target.pattern,"u")})),identified=target.id===undefined?named:named.and(scope.locator(`[id=${JSON.stringify(target.id)}],[data-ui-node-key=${JSON.stringify(target.id)}]`)),found=target.rowKey===undefined?identified:identified.and(scope.locator(`[data-ui-node-key=${JSON.stringify(target.rowKey)}]`));return target.nth===undefined?found:found.nth(target.nth);};
  const one=async(target:AccessibleTargetV1)=>{
   const list=await handles(target),count=await list.evaluate(items=>items.length);
   if(count!==1){await list.dispose();throw refusal(count===0?"step.missing":"step.ambiguous",{target:describeAccessibleTargetV1(target),count});}
   const element=(await list.getProperty("0")).asElement()!,other=theirs(target);
   const same=await other.count()===1&&await other.evaluate((node,ours)=>node===ours,element);
   if(!same)throw refusal("step.disagree",{target:describeAccessibleTargetV1(target)});
   return element;
  };
  return{
   async goto(path,signal){signal.throwIfAborted();await page.goto(new URL(path,input.origin).href,{waitUntil:"domcontentloaded"});},
   async count(target){const list=await handles(target);try{return await list.evaluate(items=>items.length);}finally{await list.dispose();}},
   async act(target,action,signal){
    signal.throwIfAborted();
    const element=await one(target);
    if(action.kind==="click")await element.click({timeout:5000});
    else if(action.kind==="press")await element.press(action.key,{timeout:5000});
    else await element.fill(action.text,{timeout:5000});
   },
   async download(target,key,signal,captureBytes=false){
    signal.throwIfAborted();
    const element=await one(target);
    const started=page.waitForEvent("download",{timeout:MATRIX_POLICY_V1.downloadMs});
    started.catch(()=>undefined);
    await element.press(key,{timeout:5000});
    const file=await started.catch(()=>{throw refusal("step.download",{target:describeAccessibleTargetV1(target),key});});
    const failure=await file.failure();
    if(failure!==null)throw refusal("step.download",{target:describeAccessibleTargetV1(target),key});
    signal.throwIfAborted();
    const stream=await file.createReadStream(),chunks:Uint8Array[]=[],limit=MATRIX_POLICY_V1.downloadCaptureBytes;
    const abort=()=>{stream.destroy();};
    signal.addEventListener("abort",abort,{once:true});
    let bytes=0;
    try{
     signal.throwIfAborted();
     for await(const chunk of stream){
      signal.throwIfAborted();
      const data=chunk as Uint8Array;
      bytes+=data.byteLength;
      if(!captureBytes)continue;
      if(bytes>limit)throw refusal("step.download-limit",{limit});
      chunks.push(data);
     }
     signal.throwIfAborted();
    }finally{signal.removeEventListener("abort",abort);stream.destroy();}
    return{filename:file.suggestedFilename(),bytes,...captureBytes?{content:Buffer.concat(chunks,bytes)}:{}};
   },
   async upload(target,key,file,signal){
    signal.throwIfAborted();
    const element=await one(target);
    const chooser=page.waitForEvent("filechooser",{timeout:MATRIX_POLICY_V1.downloadMs});
    chooser.catch(()=>undefined);
    await element.press(key,{timeout:5000});
    const opened=await chooser.catch(()=>{throw refusal("step.upload",{target:describeAccessibleTargetV1(target),key});});
    signal.throwIfAborted();
    await opened.setFiles({name:file.filename,mimeType:"application/octet-stream",buffer:Buffer.from(file.content,"utf8")});
   },
   async read(target){
    const element=await one(target);
    return element.evaluate(node=>{const at=(name:string)=>node.getAttribute(name),control=node as HTMLInputElement;return{pressed:at("aria-pressed"),selected:at("aria-selected"),expanded:at("aria-expanded"),checked:at("aria-checked")??(control.type==="checkbox"||control.type==="radio"?String(control.checked):null),disabled:control.disabled===true||at("aria-disabled")==="true",busy:at("aria-busy"),value:at("aria-valuenow")??(typeof control.value==="string"?control.value:node.textContent??""),text:(node.textContent??"").replace(/\s+/gu," ").trim()};});
   },
   probe:expression=>page.evaluate(expression),
   faults:()=>[...faults],
   close:()=>browser.close(),
  };
 }catch(error){await browser.close();throw error;}
}

const text=(language:MatrixLanguageV1,key:string,values:Readonly<Record<string,string|number>>):string=>textV1(MATRIX_TEXTS_V1.catalog,key,language,values);
const both=(key:string,values:Readonly<Record<string,string|number>>):string=>`${text("en",key,values)} / ${text("de",key,values)}`;
const refusal=(key:string,values:Readonly<Record<string,string|number>>)=>{const used=key==="step.ambiguous"?values:Object.fromEntries(Object.entries(values).filter(([name])=>name!=="count"));return new MountRefusalV1(text("en",key,used),text("de",key,used));};
const sleep=async(ms:number,signal:AbortSignal):Promise<void>=>{await sleepUnlessAborted(ms,signal);signal.throwIfAborted();};

async function settle(page:MatrixPageV1,signal:AbortSignal,attempt:()=>Promise<void>):Promise<void>{
 let last:unknown;
 while(!signal.aborted){
  const faults=page.faults();
  if(faults.length>0)throw refusal("step.faults",{faults:faults.slice(0,3).join(" | ").slice(0,300)});
  try{await attempt();return;}catch(error){last=error;}
  await sleep(MATRIX_POLICY_V1.pollMs,signal).catch(()=>undefined);
 }
 throw last??signal.reason;
}

async function single(page:MatrixPageV1,target:AccessibleTargetV1,quiet:boolean):Promise<void>{
 const count=await page.count(target);
 if(count!==1&&!quiet)throw refusal(count===0?"step.missing":"step.ambiguous",{target:describeAccessibleTargetV1(target),count});
}

function compare(target:AccessibleTargetV1,state:MatrixStateV1,observed:MatrixObservedV1,run:MatrixRunV1):void{
 const expected:Record<string,unknown>={},actual:Record<string,unknown>={};
 for(const key of ["pressed","selected","expanded","checked","disabled","busy","value"] as const)if(state[key]!==undefined&&state[key]!==observed[key]){expected[key]=state[key];actual[key]=observed[key];}
 if(state.text!==undefined){const text=resolveLabelV1(run.labels,state.text,run.language);if(observed.text!==text){expected.text=text;actual.text=observed.text;}}
 if(Object.keys(expected).length>0)throw refusal("step.state",{target:describeAccessibleTargetV1(target),actual:JSON.stringify(actual),expected:JSON.stringify(expected)});
}

async function runStep(page:MatrixPageV1,step:MatrixStepV1,run:MatrixRunV1,signal:AbortSignal):Promise<void>{
 if(step.do==="verify"){
  const verify=run.verify;
  if(verify===undefined||!Object.hasOwn(verify,step.id))throw refusal("step.verify-missing",{id:step.id});
  const observe=verify[step.id]!;
  await settle(page,signal,async()=>{
   try{await observe(page,signal);}
   catch(error){
    signal.throwIfAborted();
    throw refusal("step.verify",{id:step.id,hint:(error instanceof Error?error.message:String(error)).slice(0,200)});
   }
  });
  return;
 }
 const target=localizeTargetV1(step.target,run);
 if(step.do==="expect"){
  const {visible,count,...rest}=step.state;
  await settle(page,signal,async()=>{
   const found=await page.count(target);
   if(count!==undefined&&found!==count)throw refusal("step.state",{target:describeAccessibleTargetV1(target),actual:JSON.stringify({count:found}),expected:JSON.stringify({count})});
   if(visible===false&&found!==0)throw refusal("step.state",{target:describeAccessibleTargetV1(target),actual:JSON.stringify({visible:true}),expected:JSON.stringify({visible:false})});
   if(visible===false||count!==undefined&&Object.keys(rest).length===0)return;
   compare(target,rest,await page.read(target),run);
  });
  return;
 }
 await settle(page,signal,()=>single(page,target,false));
 if(step.do==="download"){
  const {filename,bytes,content}=await page.download(target,step.key,signal,run.verifyDownload!==undefined),minimum=step.minBytes??1;
  if(!filename.toLowerCase().endsWith(step.extension)||bytes<minimum)throw refusal("step.state",{target:describeAccessibleTargetV1(target),actual:JSON.stringify({filename,bytes}),expected:JSON.stringify({extension:step.extension,minBytes:minimum})});
  if(run.verifyDownload!==undefined){
   if(content===undefined||content.byteLength!==bytes)throw refusal("step.download-incomplete",{filename});
   try{
    await run.verifyDownload({filename,content},signal);
   }catch(error){
    signal.throwIfAborted();
    throw refusal("step.download-content",{filename,hint:(error instanceof Error?error.message:String(error)).slice(0,200)});
   }
  }
 }else if(step.do==="upload")await page.upload(target,step.key,{filename:step.filename,content:step.content},signal);
 else if(step.do==="click")await page.act(target,{kind:"click"},signal);
 else if(step.do==="fill")await page.act(target,{kind:"fill",text:step.text[run.language]},signal);
 else for(let index=0;index<(step.times??1);index++)await page.act(target,{kind:"press",key:step.key},signal);
 const faults=page.faults();
 if(faults.length>0)throw refusal("step.faults",{faults:faults.slice(0,3).join(" | ").slice(0,300)});
}
