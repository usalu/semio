"""⏰️ Builds `hub-publishes-by-the-clock-stage`: the group server publishes its tools at most once per half hour of the clock, checks every change at once, and says which tools a command runs. Usage: python3 -I hub-clock-stage.py"""
import hashlib,json,os,shutil
R='/Users/ueli/Documents/semio/';N='hub-publishes-by-the-clock-stage';S='/Users/ueli/.local/share/semio/hub-publishes-by-the-clock-stage/'
B='🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/';P=B+'🏛️sealed/';C=B+'🌐️remote-execution/🚀️offload/🔬️checkout-test/'
shutil.rmtree('/Users/ueli/.local/share/semio/hub-publishes-by-the-clock-stage',ignore_errors=True);os.makedirs(S+'base');bases={}
def put(p,t):os.makedirs(os.path.dirname(S+'tree/'+p),exist_ok=True);open(S+'tree/'+p,'w',encoding='utf8').write(t)
def edit(p,*pairs):
    b=open(R+p,'rb').read();h=hashlib.sha256(b).hexdigest();bases[p]=h;open(S+'base/'+h,'wb').write(b);t=b.decode()
    for a,c in pairs:assert t.count(a)==1,(p[-50:],t.count(a),a[:90]);t=t.replace(a,c)
    put(p,t)
def new(p,t):bases[p]=None;put(p,t)
new(P+'⏰️clock/🟦️.ts','''/** ⏰️ When the group server publishes its tools by itself: at most once per slot of the clock (`promotion.clock`), so that the workers, who need the version the server runs, do not renew their tools for every edit. Every change is checked at once all the same; only the publishing waits. A landing and `SEMIO_REPO_SEAL=promote` publish at any time.
 * @see ../🚦️trampoline/🟦️.ts the start of a command, ../../🌐️remote-execution/🚀️offload/🔬️checkout-test/🛫️flight/🟦️.ts the test service of the same machine */
import{readFileSync}from"node:fs";
import{join}from"node:path";
import{readSealedPointerV1,readSealedReceiptV1,sealedChangedAtV1,sealedDriftSessionV1,sealedEntryOfV1,sealedPolicyV1,sealedTreeDriftV1,writeSealedFileV1,type SealedEntryV1,type SealedPolicyV1}from"../🟦️.ts";

/** 👣️ What a machine that keeps the clock does with changed tools now: publish them, check whether they could be published, or wait because this state was checked already. */
export type SealedClockStepV1="publish"|"check"|"wait";
/** 🔎️ The last check that ended with a verdict; `path` and `message` say why the tools could not be published. */
export type SealedClockCheckV1=Readonly<{version:1;startedAtMs:number;endedAtMs:number;status:"promotable"|"refused";path?:string;message?:string}>;
/** ⏰️ The clock of one machine: the step, when the next publication is due, how many tool files changed since the last one, the first of them, and when that last one was. */
export type SealedClockV1=Readonly<{step:SealedClockStepV1;nextMs:number;publishedAtMs:number;count:number;first:string|undefined}>;

/** ⚖️ The rule. A publication is due in the first slot after the last one, and stays due while the last attempt failed, so a repair of broken tools never waits for the clock; a time in the future counts as none. Pure.
 * @see ../🧪️tests/⏰️clock/🐍️.py */
export function sealedClockStepV1(input:Readonly<{nowMs:number;publishedAtMs:number;everyMilliseconds:number;changedAtMs:number;checkedAtMs?:number;failedAtMs?:number}>):Readonly<{step:SealedClockStepV1;nextMs:number}>{
 const slot=(at:number)=>Math.floor(at/input.everyMilliseconds),{nowMs,publishedAtMs}=input;
 if(publishedAtMs>nowMs||slot(nowMs)>slot(publishedAtMs)||input.failedAtMs!==undefined&&input.failedAtMs>=publishedAtMs)return{step:"publish",nextMs:nowMs};
 return{step:input.checkedAtMs!==undefined&&input.checkedAtMs>input.changedAtMs?"wait":"check",nextMs:(slot(publishedAtMs)+1)*input.everyMilliseconds};
}

const parse=(path:string):Record<string,unknown>|undefined=>{try{const value=JSON.parse(readFileSync(path,"utf8")) as unknown;return typeof value==="object"&&value!==null&&!Array.isArray(value)?value as Record<string,unknown>:undefined;}catch{return undefined;}};
const checkPath=(entry:SealedEntryV1):string=>join(entry.directory,"check.json");

/** 🖥️ Whether this machine keeps the clock: it is the server of its group. */
export function sealedClockKeptV1(root:string,policy:SealedPolicyV1=sealedPolicyV1):boolean{
 const machine=parse(join(root,".cache","f","machine.json"));
 return typeof machine?.originId==="string"&&typeof machine.groupId==="string"&&machine.originId===machine.groupId+policy.promotion.clock.hostSuffix;
}
/** 📖️ The last check of the door at `entry`, `undefined` when there is none. */
export function readSealedClockCheckV1(entry:SealedEntryV1):SealedClockCheckV1|undefined{
 const value=parse(checkPath(entry));
 return value?.version===1&&typeof value.startedAtMs==="number"&&typeof value.endedAtMs==="number"&&(value.status==="promotable"||value.status==="refused")?value as unknown as SealedClockCheckV1:undefined;
}
/** 📝️ Records a check beside the pointer of the door. */
export const writeSealedClockCheckV1=(entry:SealedEntryV1,check:SealedClockCheckV1):void=>writeSealedFileV1(checkPath(entry),JSON.stringify(check));

/** 🧭️ The clock of the machine at `root` for its published `entries` (the door first), `undefined` on a machine that does not keep it. Tools that are not published at all, or that nothing changed, wait for nothing. */
export function sealedClockV1(root:string,entries:readonly string[],policy:SealedPolicyV1=sealedPolicyV1,nowMs:number=Date.now()):SealedClockV1|undefined{
 if(!sealedClockKeptV1(root,policy))return undefined;
 const session=sealedDriftSessionV1(),changed=new Set<string>();let publishedAtMs=0,whole=true;
 for(const path of entries){
  const entry=sealedEntryOfV1(root,path,policy),pointer=readSealedPointerV1(entry),tree=pointer===undefined?undefined:readSealedReceiptV1(entry,pointer.digest)?.tree;
  if(pointer===undefined||!tree){whole=false;continue;}
  publishedAtMs=Math.max(publishedAtMs,pointer.promotedAtMs);
  for(const file of sealedTreeDriftV1(root,tree,policy,process.env,session).changed)changed.add(file);
 }
 const paths=[...changed].sort(),facts={publishedAtMs,count:paths.length,first:paths[0]};
 if(!whole||paths.length===0)return Object.freeze({step:"publish" as const,nextMs:nowMs,...facts});
 const door=sealedEntryOfV1(root,entries[0]!,policy),group=parse(join(door.directory,"group.json")),failedAtMs=(group?.status==="failed"||group?.status==="incoherent")&&typeof group.endedAtMs==="number"?group.endedAtMs:undefined,checkedAtMs=readSealedClockCheckV1(door)?.startedAtMs;
 return Object.freeze({...sealedClockStepV1({nowMs,publishedAtMs,everyMilliseconds:policy.promotion.clock.everyMilliseconds,changedAtMs:sealedChangedAtV1(root,paths),...checkedAtMs===undefined?{}:{checkedAtMs},...failedAtMs===undefined?{}:{failedAtMs}}),...facts});
}
''')
edit(P+'🔣️.json',('    "noticeMilliseconds": 300000,\n','    "noticeMilliseconds": 300000,\n    "clock": {\n      "everyMilliseconds": 1800000,\n      "hostSuffix": "-server"\n    },\n'),
 ('    "background": {\n','''    "clockWaits": {
      "en": "[implementation] {count} tool file(s) changed (first: {first}) and are not in use yet: this command runs the tools published at {promoted} (snapshot {digest}). This machine publishes by the clock: the first command after {next} takes the changes over; {variable}=promote does it now. Changes that would break the tools are looked for at once.",
      "de": "[implementation] {count} Werkzeugdatei(en) haben sich geändert (zuerst: {first}) und gelten noch nicht: Dieser Befehl läuft mit den um {promoted} veröffentlichten Werkzeugen (Schnappschuss {digest}). Dieser Rechner veröffentlicht nach der Uhr: Der erste Befehl nach {next} übernimmt die Änderungen; {variable}=promote tut es sofort. Nach Änderungen, die die Werkzeuge zerstören würden, wird sofort gesucht."
    },
    "background": {\n'''))
import re
t=open(R+P+'🧬️schema/🔣️.json',encoding='utf8').read();i=t.index('      "required": [\n        "promoter",');texts=t[i:t.index(']',i)];assert '"background"' in texts
a='''        "noticeMilliseconds",
        "current",
        "stage",
        "adoption",''';assert t.count(a)==1
j=t.index('        "noticeMilliseconds": {');props=re.search(r'\n      "properties": \{\n        "promoter": ',t)
edit(P+'🧬️schema/🔣️.json',(a,a.replace('        "current",','        "clock",\n        "current",')),
 ('        "noticeMilliseconds": {','        "clock": {"description": "⏰️ EN: The server of a group publishes changed tools by itself at most once per `everyMilliseconds` of the clock; a machine is the server when its origin is its group plus `hostSuffix`. Every change is checked at once, a failed publication is repeated as soon as the tree changed, and a landing or a `promote` run never waits. DE: Der Server einer Gruppe veröffentlicht geänderte Werkzeuge von sich aus höchstens einmal je `everyMilliseconds` der Uhr; Server ist der Rechner, dessen Origin aus Gruppe und `hostSuffix` besteht. Jede Änderung wird sofort geprüft, eine gescheiterte Veröffentlichung wird wiederholt, sobald sich der Baum geändert hat, und eine Landung oder ein `promote`-Lauf wartet nie.","type": "object","additionalProperties": false,"required": ["everyMilliseconds", "hostSuffix"],"properties": {"everyMilliseconds": {"type": "integer","minimum": 60000},"hostSuffix": {"type": "string","minLength": 1}}},\n        "noticeMilliseconds": {'),
 (texts,texts.replace('        "background"','        "clockWaits",\n        "background"',1)))
edit(P+'🟦️.ts',('noticeMilliseconds:number;current:readonly','noticeMilliseconds:number;clock:Readonly<{everyMilliseconds:number;hostSuffix:string}>;current:readonly'))
G=P+'🚦️trampoline/🧲️group/🟦️.ts'
edit(G,
 ('import{backgroundPromotionEnvironmentV1}from"../🌡️background/🟦️.ts";\n','import{backgroundPromotionEnvironmentV1}from"../🌡️background/🟦️.ts";\nimport{writeSealedClockCheckV1,type SealedClockCheckV1}from"../../⏰️clock/🟦️.ts";\n'),
 ('import{readSealedPointerV1,sealedEntryOfV1,','import{readSealedBlockedV1,readSealedPointerV1,sealedEntryOfV1,'),
 ('/** 📒️ The record a worker leaves','''/** 🔌️ What a check needs from its host; `stage` prepares one entry without publishing it, `discard` takes that away again. */
export interface GroupCheckPortsV1 extends Pick<GroupRefreshPortsV1,"capacity"|"now">{
 readonly stage:(root:string,path:string,environment:NodeJS.ProcessEnv,signal:AbortSignal,generation:NxAuthorizerReadSessionV1,due:()=>Promise<void>)=>Promise<Readonly<{status:string}>>;
 readonly discard:(root:string,path:string,staged:Readonly<{status:string}>)=>Promise<unknown>;
}
const checkPortsV1=():GroupCheckPortsV1=>({
 capacity:defaultPortsV1().capacity,now:Date.now,
 stage:async(root,path,environment,signal,generation,due)=>(await import("../../🔁️promoter/🟦️.ts")).promoteLiveTreeV1(root,path,environment,()=>{},signal,{generation,due,stage:true,current:true}),
 discard:async(root,path,staged)=>(await import("../../🔁️promoter/🟦️.ts")).discardStagedLiveTreeV1(root,path,staged as never),
});

/** 🔎️ Checks whether the live tools could be published, without publishing them: every entry is prepared as for a publication (captured, parsed, its imports proven, started once) and thrown away again. It asks for the live files as they are: a publication may keep a broken file at its last proven bytes, but a broken file is just what a check has to name. No pointer moves, so no command and no worker sees the outcome; the record beside the door says it. `undefined` when no verdict was reached (no memory, a moving tree, a cancellation): the next command asks again.
 * @see ../../⏰️clock/🟦️.ts */
export async function checkSealedGroupV1(input:Readonly<{root:string;door:string;kernels:readonly string[];environment:NodeJS.ProcessEnv;signal:AbortSignal;policy?:SealedPolicyV1;ports?:Partial<GroupCheckPortsV1>}>):Promise<SealedClockCheckV1|undefined>{
 const policy=input.policy??sealedPolicyV1,ports={...checkPortsV1(),...input.ports},startedAtMs=ports.now();let verdict:SealedClockCheckV1|undefined;
 try{
  const code=await ports.capacity(input.environment,input.signal,async(admitted,signal,due)=>{
   const generation=createNxAuthorizerReadSessionV1();
   try{
    for(const path of [input.door,...input.kernels]){
     signal.throwIfAborted();
     const entry=entrySessionV1(generation,due);
     try{
      const staged=await ports.stage(input.root,path,admitted,signal,entry.session,due);
      if(staged.status==="staged")await ports.discard(input.root,path,staged);
      if(staged.status==="blocked"){const row=readSealedBlockedV1(sealedEntryOfV1(input.root,path,policy))?.rows[0];verdict={version:1,startedAtMs,endedAtMs:ports.now(),status:"refused",...row===undefined?{}:{path:row.path,message:row.message}};return 0;}
      if(!["staged","current",...acceptedV1].includes(staged.status))return 75;
     }finally{entry.release();}
    }
   }finally{releaseNxAuthorizerReadSessionV1(generation);}
   verdict={version:1,startedAtMs,endedAtMs:ports.now(),status:"promotable"};return 0;
  });
  if(code!==0||verdict===undefined)return undefined;
 }catch{return undefined;}
 writeSealedClockCheckV1(sealedEntryOfV1(input.root,input.door,policy),verdict);
 return verdict;
}

/** 📒️ The record a worker leaves'''),
 ('export function startGroupRefreshV1(root:string,door:string,kernels:readonly string[],environment:NodeJS.ProcessEnv):number|undefined{','export function startGroupRefreshV1(root:string,door:string,kernels:readonly string[],environment:NodeJS.ProcessEnv,check=false):number|undefined{'),
 ('[fileURLToPath(import.meta.url),root,door,...kernels]','[fileURLToPath(import.meta.url),...check?["--check"]:[],root,door,...kernels]'),
 ('(the worker asks the capacity queue for its own reservation) and answers its process id.','(the worker asks the capacity queue for its own reservation) and answers its process id; with `check` it only runs {@link checkSealedGroupV1}.'),
 (' const[root,door,...kernels]=process.argv.slice(2),policy=',' const words=process.argv.slice(2),checking=words[0]==="--check",[root,door,...kernels]=checking?words.slice(1):words,policy='),
 (' const startedAtMs=Date.now();write({startedAtMs,status:"running"});\n try{',' const startedAtMs=Date.now();\n if(checking)process.exitCode=(await checkSealedGroupV1({root:root!,door:door!,kernels,environment:process.env,signal:stop.signal}))===undefined?75:0;\n else{write({startedAtMs,status:"running"});\n try{'),
 ('message:String((error as Error)?.message??error).slice(0,300)});process.exitCode=1;}\n}','message:String((error as Error)?.message??error).slice(0,300)});process.exitCode=1;}}\n}'))
edit(P+'🚦️trampoline/🟦️.ts',
 ('import{ownedPinEnvironmentV1,scopedPinEnvironmentV1}from"../🪪️pin-scope/🟦️.ts";\n','import{ownedPinEnvironmentV1,scopedPinEnvironmentV1}from"../🪪️pin-scope/🟦️.ts";\nimport{sealedClockKeptV1,sealedClockV1}from"../⏰️clock/🟦️.ts";\n'),
 ('const hostKernelEntryV1=','/** 🗂️ Every entry one whole publication covers: the door first, then every kernel. */\nexport const sealedPublicationEntriesV1=():readonly string[]=>[repositoryCommandKernelKeyV1(fileURLToPath(new URL("../🚪️entry/🟦️.ts",import.meta.url))),...everyKernelEntryV1()];\nconst hostKernelEntryV1='),
 ('kernels:readonly string[],environment:NodeJS.ProcessEnv)=>number|undefined;readonly policy?','kernels:readonly string[],environment:NodeJS.ProcessEnv,check?:boolean)=>number|undefined;readonly policy?'),
 ('spread:publicationSpreadV1(hostname(),policy.promotion.spreadMilliseconds)}','spread:sealedClockKeptV1(root,policy)?0:publicationSpreadV1(hostname(),policy.promotion.spreadMilliseconds)}'),
 (' const requestGroupRefreshV1=async(pointer:SealedPointerV1,incoherent:boolean)=>{\n',' const publicationKernels=options.entry?allKernels:everyKernel;\n const requestGroupRefreshV1=async(pointer:SealedPointerV1,incoherent:boolean,check=false)=>{\n  const kernels=sealedClockKeptV1(root,policy)?publicationKernels:allKernels;\n'),
 ('deferDrift||inheritedGroup||allKernels.length===0||Date.now()-pointer.promotedAtMs<policy.promotion.group.debounceMilliseconds)return;','deferDrift||inheritedGroup||kernels.length===0&&!options.groupRefresh||!check&&Date.now()-pointer.promotedAtMs<policy.promotion.group.debounceMilliseconds)return;'),
 ('options.groupRefresh(root,entry,allKernels,environment):(await import("./🧲️group/🟦️.ts")).startGroupRefreshV1(root,entry,allKernels,environment);','options.groupRefresh(root,entry,kernels,environment,check):(await import("./🧲️group/🟦️.ts")).startGroupRefreshV1(root,entry,kernels,environment,check);'),
 ('nameBackgroundPromotionV1(store,pid,Date.now());say(sealedTextV1(languages,incoherent?"groupRefresh":"background"','nameBackgroundPromotionV1(store,pid,Date.now());if(!check)say(sealedTextV1(languages,incoherent?"groupRefresh":"background"'),
 (' if(refreshPointer&&!foregroundStarted&&!groupRefreshRequested&&!stop.signal.aborted)await startBackgroundV1(refreshPointer);\n',''' if(refreshPointer&&!foregroundStarted&&!groupRefreshRequested&&!stop.signal.aborted){
  const clock=sealedClockV1(root,[entry,...publicationKernels],policy);
  if(clock===undefined||clock.step==="publish")await startBackgroundV1(refreshPointer);
  else{
   const at=(time:number)=>new Date(time).toTimeString().slice(0,8);
   say(sealedTextV1(languages,"clockWaits",{count:clock.count,first:clock.first??"-",digest:refreshPointer.digest.slice(0,12),promoted:at(clock.publishedAtMs),next:at(clock.nextMs),variable:policy.modeVariable},policy)+"\\n");
   if(clock.step==="check")await requestGroupRefreshV1(refreshPointer,false,true);
  }
 }
'''))
edit(C+'🛫️flight/🟦️.ts',
 ('inputs?(also:readonly string[]):string|undefined;debounce?:ImplementationDebounceV1}>;','inputs?(also:readonly string[]):string|undefined;debounce?:ImplementationDebounceV1;clock?():boolean}>;'),
 ('and tells `waiting` while it waits for memory. */','and tells `waiting` while it waits for memory; `clock`, on a machine that publishes by the clock, says whether a promotion nobody waits for is due by it as well.\n * @see ../../../../🏛️sealed/⏰️clock/🟦️.ts */'),
 ('behind===undefined||implementationPromotionDueV1(behind,ports.now(),ports.debounce);','behind===undefined||implementationPromotionDueV1(behind,ports.now(),ports.debounce)&&ports.clock?.()!==false;'))
edit(C+'👷️worker/🟦️.ts',
 ('import {proveSealedLiveExactV1} from "../../../../🏛️sealed/🪞️live-exact/🛫️run/🟦️.ts";\n','import {proveSealedLiveExactV1} from "../../../../🏛️sealed/🪞️live-exact/🛫️run/🟦️.ts";\nimport {sealedClockKeptV1,sealedClockV1} from "../../../../🏛️sealed/⏰️clock/🟦️.ts";\nimport {sealedPublicationEntriesV1} from "../../../../🏛️sealed/🚦️trampoline/🟦️.ts";\n'),
 (' const flight=createImplementationFlightV1({now,',' let looked:Readonly<{atMs:number;due:boolean}>|undefined;\n const clock=():boolean=>{if(looked===undefined||now()-looked.atMs>=CLOCK_LOOK_MILLISECONDS){const step=sealedClockV1(root,sealedPublicationEntriesV1(),undefined,now())?.step;looked={atMs:now(),due:step===undefined||step==="publish"};}return looked.due;};\n const flight=createImplementationFlightV1({now,'),
 ('/** 🔏️ The implementation port of a real worker, one single flight','/** 👀️ How long one look at the publication clock holds: it compares every tool file with the published ones. */\nconst CLOCK_LOOK_MILLISECONDS=15000;\n\n/** 🔏️ The implementation port of a real worker, one single flight'),
 ('CHECKOUT_SERVES_POLICY_V1.promotionSpreadMilliseconds)}},prove:proven,','CHECKOUT_SERVES_POLICY_V1.promotionSpreadMilliseconds)}},...sealedClockKeptV1(root)?{clock}:{},prove:proven,'))
T=P+'📊️status/'
edit(T+'🧬️schema/🔣️.json',
 ('          "drift": "Live files that differ from the sealed tree: {count}.",','          "clock": "This machine publishes changed tools by the clock, every {minutes} min. Until then every command here runs the published tools, not the live files.",\n          "clockNext": "Next publication: with the first command after {at}, or at once with {variable}=promote.",\n          "clockDue": "A publication is due: it starts with the next command, once the files are quiet.",\n          "clockPromotable": "Last check {age} ago: the changed tools can be published.",\n          "clockRefused": "Last check {age} ago: the changed tools can NOT be published: {path}: {message}",\n          "drift": "Live files that differ from the sealed tree: {count}.",'),
 ('          "drift": "Lebende Dateien, die vom versiegelten Baum abweichen: {count}.",','          "clock": "Dieser Rechner veröffentlicht geänderte Werkzeuge nach der Uhr, alle {minutes} min. Bis dahin läuft hier jeder Befehl mit den veröffentlichten Werkzeugen, nicht mit den lebenden Dateien.",\n          "clockNext": "Nächste Veröffentlichung: mit dem ersten Befehl nach {at}, oder sofort mit {variable}=promote.",\n          "clockDue": "Eine Veröffentlichung ist fällig: Sie beginnt mit dem nächsten Befehl, sobald die Dateien ruhig sind.",\n          "clockPromotable": "Letzte Prüfung vor {age}: Die geänderten Werkzeuge lassen sich veröffentlichen.",\n          "clockRefused": "Letzte Prüfung vor {age}: Die geänderten Werkzeuge lassen sich NICHT veröffentlichen: {path}: {message}",\n          "drift": "Lebende Dateien, die vom versiegelten Baum abweichen: {count}.",'))
edit(T+'🟦️.ts',
 ('import schema from"./🧬️schema/🔣️.json"with{type:"json"};\n','import schema from"./🧬️schema/🔣️.json"with{type:"json"};\nimport{readSealedClockCheckV1,sealedClockV1,type SealedClockCheckV1,type SealedClockV1}from"../⏰️clock/🟦️.ts";\n'),
 ('const parse=(path:string):unknown=>','''/** ⏰️ The lines about the publication clock in one language; none on a machine that does not keep it. A check older than the last publication says nothing about the files of now and is left out. Pure.
 * @see ../⏰️clock/🟦️.ts */
export function formatSealedClockV1(language:"en"|"de",clock:SealedClockV1|undefined,check:SealedClockCheckV1|undefined,nowMs:number,policy:SealedPolicyV1=sealedPolicyV1):readonly string[]{
 if(clock===undefined)return[];
 const text=T[language],lines=[fill(text.clock,{minutes:Math.round(policy.promotion.clock.everyMilliseconds/60000)})];
 if(clock.count>0){
  lines.push(clock.step==="publish"?text.clockDue:fill(text.clockNext,{at:new Date(clock.nextMs).toTimeString().slice(0,8),variable:policy.modeVariable}));
  if(check!==undefined&&check.startedAtMs>=clock.publishedAtMs)lines.push(fill(check.status==="promotable"?text.clockPromotable:text.clockRefused,{age:ageOf(language,nowMs-check.endedAtMs),path:check.path??"-",message:check.message??"-"}));
 }
 return Object.freeze(lines);
}

/** 🔭️ The lines about the publication clock of a workspace right now; `entries` are those of one whole publication, the door first. */
export const readSealedClockLinesV1=(language:"en"|"de",workspace:string,entries:readonly string[],nowMs:number,policy:SealedPolicyV1=sealedPolicyV1):readonly string[]=>formatSealedClockV1(language,sealedClockV1(workspace,entries,policy,nowMs),entries[0]===undefined?undefined:readSealedClockCheckV1(sealedEntryOfV1(workspace,entries[0],policy)),nowMs,policy);

const parse=(path:string):unknown=>'''))
edit(B+'🌡️host-capacity/⌨️command/🟦️.ts',
 ('import {formatSealedStatusV1,readSealedStatusV1,sealedWorkspaceOfV1} from "../../🏛️sealed/📊️status/🟦️.ts";\n','import {formatSealedStatusV1,readSealedClockLinesV1,readSealedStatusV1,sealedWorkspaceOfV1} from "../../🏛️sealed/📊️status/🟦️.ts";\nimport {sealedPublicationEntriesV1} from "../../🏛️sealed/🚦️trampoline/🟦️.ts";\n'),
 ('  if(sealed!==undefined)for(const line of formatSealedStatusV1(language,sealed,now()))context.write(line);\n','  if(sealed!==undefined)for(const line of [...formatSealedStatusV1(language,sealed,now()),...readSealedClockLinesV1(language,sealedRoot!,sealedPublicationEntriesV1(),now())])context.write(line);\n'))
D=P+'🧪️tests/⏰️clock/'
H=1800000
rows=[
 ("the first change in a new slot is published",dict(nowMs=10*H+1,publishedAtMs=9*H+5,changedAtMs=10*H)),
 ("the second change in the same slot is only checked",dict(nowMs=10*H+900,publishedAtMs=10*H+5,changedAtMs=10*H+800)),
 ("a state that was checked already waits",dict(nowMs=10*H+2000,publishedAtMs=10*H+5,changedAtMs=10*H+800,checkedAtMs=10*H+900)),
 ("a change after the check is checked again",dict(nowMs=10*H+3000,publishedAtMs=10*H+5,changedAtMs=10*H+2500,checkedAtMs=10*H+900)),
 ("a change in the same moment as the check is checked again",dict(nowMs=10*H+3000,publishedAtMs=10*H+5,changedAtMs=10*H+900,checkedAtMs=10*H+900)),
 ("the last moment of a slot still waits",dict(nowMs=11*H-1,publishedAtMs=10*H,changedAtMs=10*H+1,checkedAtMs=10*H+2)),
 ("the first moment of the next slot publishes",dict(nowMs=11*H,publishedAtMs=10*H,changedAtMs=10*H+1,checkedAtMs=10*H+2)),
 ("after a failed publication the next change does not wait",dict(nowMs=10*H+4000,publishedAtMs=10*H+5,changedAtMs=10*H+3000,failedAtMs=10*H+2000)),
 ("a failure before the last publication is over",dict(nowMs=10*H+4000,publishedAtMs=10*H+2500,changedAtMs=10*H+3000,failedAtMs=10*H+2000)),
 ("a landing opens the slot of its own time",dict(nowMs=10*H+4000,publishedAtMs=10*H+3500,changedAtMs=10*H+3900)),
 ("a publication dated in the future counts as none",dict(nowMs=10*H,publishedAtMs=99*H,changedAtMs=10*H-5))]
new(D+'🔣️.json',json.dumps({"everyMilliseconds":H,"cases":[{"name":n,**v} for n,v in rows],"day":[[0,"publish"],[2,"check"],[29,"check"],[31,"publish"],[59,"check"],[60,"publish"],[150,"publish"],[151,"check"]]},ensure_ascii=False,indent=1)+'\n')
new(D+'🐍️.py',"""#!/usr/bin/env python3
\"\"\"🐍️ Independent oracle of the publication clock: it walks the ticks of the clock one by one instead of dividing.\"\"\"
import json
import os

with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf-8") as handle:
    TABLE = json.load(handle)
EVERY = TABLE["everyMilliseconds"]


def tick_after(at):
    tick = 0
    while tick <= at:
        tick += EVERY
    return tick


def judge(row):
    now, published = row["nowMs"], row["publishedAtMs"]
    due = published > now or tick_after(published) <= now
    failed = "failedAtMs" in row and not row["failedAtMs"] < published
    if due or failed:
        return ["publish", now]
    known = "checkedAtMs" in row and row["changedAtMs"] < row["checkedAtMs"]
    return ["wait" if known else "check", tick_after(published)]


def day():
    published, steps = None, []
    for minute, _ in TABLE["day"]:
        now = 1000 * EVERY + minute * 60000
        step = "publish" if published is None or tick_after(published) <= now else "check"
        if step == "publish":
            published = now
        steps.append(step)
    return steps


print(json.dumps({"cases": [judge(row) for row in TABLE["cases"]], "day": day()}))
""")
new(D+'🟦️.test.ts',"""/** ⏰️ Law: the group server publishes its tools at most once per slot of the clock, checks every change at once without moving a pointer, repairs broken tools without waiting, and any other machine publishes as before.
 * @see ../../⏰️clock/🟦️.ts */
import{afterAll,expect,test}from"bun:test";
import{spawnSync}from"node:child_process";
import{existsSync,mkdirSync,rmSync,writeFileSync}from"node:fs";
import{dirname,join}from"node:path";
import{fileURLToPath}from"node:url";
import{readSealedClockCheckV1,sealedClockKeptV1,sealedClockStepV1,sealedClockV1}from"../../⏰️clock/🟦️.ts";
import{discardStagedSealedV1,resolveSealedImplementationV1,type SealedStagedV1}from"../../📤️promotion/🟦️.ts";
import{checkSealedGroupV1,type GroupCheckPortsV1}from"../../🚦️trampoline/🧲️group/🟦️.ts";
import{formatSealedClockV1}from"../../📊️status/🟦️.ts";
import{readSealedPointerV1,sealedEntryOfV1,writeSealedFileV1,type SealedPolicyV1}from"../../🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,setFixtureTreeV1,testPolicyV1}from"../🧫️fixtures/🟦️.ts";
import table from"./🔣️.json"with{type:"json"};

const here=dirname(fileURLToPath(import.meta.url)),roots:string[]=[];
afterAll(()=>{for(const root of roots)rmSync(root,{recursive:true,force:true});});
const oracle=JSON.parse(spawnSync(process.platform==="win32"?"python":"python3",["-I",join(here,"🐍️.py")],{encoding:"utf8"}).stdout) as{cases:[string,number][];day:string[]};

for(const[index,row]of table.cases.entries())test(row.name,()=>{const got=sealedClockStepV1({...row,everyMilliseconds:table.everyMilliseconds});expect<unknown>([got.step,got.nextMs]).toEqual(oracle.cases[index]!);});

test("a day of edits costs one publication per slot with a change, as the oracle that walks the ticks counts it",()=>{
 let publishedAtMs=0;const base=1000*table.everyMilliseconds;
 const steps=table.day.map(([minute])=>{const nowMs=base+Number(minute)*60000,{step}=sealedClockStepV1({nowMs,publishedAtMs,everyMilliseconds:table.everyMilliseconds,changedAtMs:nowMs-1});if(step==="publish")publishedAtMs=nowMs;return step;});
 expect<unknown>(steps).toEqual(oracle.day);expect<unknown>(steps).toEqual(table.day.map(row=>row[1]));
});

const EVERY=1e12,policy:SealedPolicyV1={...testPolicyV1,promotion:{...testPolicyV1.promotion,clock:{...testPolicyV1.promotion.clock,everyMilliseconds:EVERY}}},later=(Math.floor(Date.now()/EVERY)+1)*EVERY+1;
const workspace=(origin:string)=>{const root=makeFixtureWorkspaceV1("A");roots.push(root);mkdirSync(join(root,".cache/f"),{recursive:true});writeFileSync(join(root,".cache/f/machine.json"),JSON.stringify({version:1,originId:origin,groupId:"g7"}));return root;};
const dependencies=(root:string)=>({capture:fixtureCaptureV1(root),loader:fixtureLoaderV1,policy}),publish=(root:string)=>resolveSealedImplementationV1(root,sealedEntryOfV1(root,fixtureEntryV1,policy),dependencies(root));
const ports=(root:string):Partial<GroupCheckPortsV1>=>({capacity:async(environment,signal,work)=>work(environment,signal,()=>Promise.resolve()),stage:path=>resolveSealedImplementationV1(path,sealedEntryOfV1(path,fixtureEntryV1,policy),{...dependencies(root),stage:true,current:true}),discard:async(path,_entry,staged)=>discardStagedSealedV1(sealedEntryOfV1(path,fixtureEntryV1,policy),staged as SealedStagedV1)});
const check=(root:string,extra:Partial<GroupCheckPortsV1>={})=>checkSealedGroupV1({root,door:fixtureEntryV1,kernels:[],environment:{},signal:new AbortController().signal,policy,ports:{...ports(root),...extra}});
const clock=(root:string,now=Date.now())=>sealedClockV1(root,[fixtureEntryV1],policy,now),published=(root:string)=>readSealedPointerV1(sealedEntryOfV1(root,fixtureEntryV1,policy))!.digest,rest=()=>new Promise(done=>setTimeout(done,30));

test("only the server of a group keeps the clock",()=>{
 expect(sealedClockKeptV1(workspace("g7-server"),policy)).toBe(true);
 for(const origin of ["g7-m21","g8-server","server",""])expect(sealedClockKeptV1(workspace(origin),policy),origin).toBe(false);
 const bare=makeFixtureWorkspaceV1("A");roots.push(bare);expect(sealedClockKeptV1(bare,policy)).toBe(false);expect(clock(bare)).toBeUndefined();
});

test("the night of flow-grant: an export that another tool file needs disappears in the middle of a slot; the check names it at once, nothing is published, and the repair is published in the next slot",async()=>{
 const root=workspace("g7-server"),entry=sealedEntryOfV1(root,fixtureEntryV1,policy);await publish(root);const before=published(root);await rest();
 writeFileSync(join(root,"tool/helper.ts"),'export const other="lost";');
 expect(clock(root)).toMatchObject({step:"check",count:1,first:"tool/helper.ts"});
 const refused=await check(root);
 expect(refused?.status).toBe("refused");expect(refused!.path).toContain("tool/entry.ts");expect(refused!.message).toMatch(/\\bv\\b/u);
 expect(readSealedClockCheckV1(entry)).toEqual(refused!);expect(published(root),"the published tools are untouched").toBe(before);
 expect(clock(root)?.step,"one state is checked once").toBe("wait");
 for(const[language,word]of[["en","can NOT be published"],["de","NICHT veröffentlichen"]]as const)expect(formatSealedClockV1(language,clock(root),refused,Date.now(),policy).join(" ")).toContain(word);
 await rest();setFixtureTreeV1(root,"B");
 expect(clock(root)?.step).toBe("check");
 expect((await check(root))?.status).toBe("promotable");expect(published(root)).toBe(before);
 expect(clock(root)?.step).toBe("wait");expect(clock(root,later)?.step).toBe("publish");
 await publish(root);expect(published(root)).not.toBe(before);
},60000);

test("a check leaves no snapshot behind, and one that reaches no verdict records nothing",async()=>{
 const root=workspace("g7-server"),entry=sealedEntryOfV1(root,fixtureEntryV1,policy);await publish(root);await rest();setFixtureTreeV1(root,"C");let staged="";
 expect(await check(root,{stage:async()=>({status:"busy"})})).toBeUndefined();expect(readSealedClockCheckV1(entry)).toBeUndefined();expect(clock(root)?.step).toBe("check");
 expect(await check(root,{capacity:async()=>{throw Error("no memory");}})).toBeUndefined();expect(readSealedClockCheckV1(entry)).toBeUndefined();
 const own=ports(root);await check(root,{discard:async(path,name,value)=>{staged=(value as unknown as SealedStagedV1).pointer.digest;return own.discard!(path,name,value);}});
 expect(staged).toMatch(/^[0-9a-f]{64}$/u);expect(existsSync(entry.snapshot(staged))).toBe(false);
},60000);

test("a publication that failed makes the next change due in the same slot, a later publication ends that",async()=>{
 const root=workspace("g7-server"),entry=sealedEntryOfV1(root,fixtureEntryV1,policy);await publish(root);await rest();setFixtureTreeV1(root,"B");
 const record=join(entry.directory,"group.json"),failed=(endedAtMs:number)=>writeSealedFileV1(record,JSON.stringify({version:1,pid:1,startedAtMs:endedAtMs-1,endedAtMs,status:"failed"}));
 failed(Date.now());expect(clock(root)?.step).toBe("publish");
 failed(readSealedPointerV1(entry)!.promotedAtMs-1);expect(clock(root)?.step).toBe("check");
},60000);

test("the lines of the status say in both languages that commands run the published tools, and nothing on another machine",()=>{
 const now=new Date(2026,11,29,10,12).getTime(),state={step:"check" as const,nextMs:new Date(2026,11,29,10,30).getTime(),publishedAtMs:now-60000,count:2,first:"a.ts"},good={version:1 as const,startedAtMs:now-9000,endedAtMs:now-5000,status:"promotable" as const};
 const english=formatSealedClockV1("en",state,good,now),german=formatSealedClockV1("de",state,good,now);
 expect(english).toHaveLength(3);expect(german).toHaveLength(3);expect(english[0]).toContain("every 30 min");expect(english[0]).toContain("published tools, not the live files");expect(german[0]).toContain("nicht mit den lebenden Dateien");expect(english[1]).toContain("10:30:00");expect(german[1]).toContain("SEMIO_REPO_SEAL=promote");
 expect(formatSealedClockV1("en",state,{...good,startedAtMs:now-120000},now),"a check from before the last publication is left out").toHaveLength(2);
 expect(formatSealedClockV1("en",{...state,count:0},good,now)).toHaveLength(1);expect(formatSealedClockV1("en",undefined,good,now)).toEqual([]);
});
""")
edit(P+'🧪️tests/🧫️fixtures/📜️trampoline.ts',
 ('import{spawn}from"node:child_process";\n','import{spawn}from"node:child_process";\nimport{writeFileSync}from"node:fs";\n'),
 ('...process.env.FIXTURE_SETTLE?{settleMilliseconds:Number(process.env.FIXTURE_SETTLE)}:{}}}})','...process.env.FIXTURE_SETTLE?{settleMilliseconds:Number(process.env.FIXTURE_SETTLE)}:{},...process.env.FIXTURE_CLOCK?{clock:{...sealedPolicyV1.promotion.clock,everyMilliseconds:Number(process.env.FIXTURE_CLOCK)}}:{}}},...process.env.FIXTURE_GROUP?{groupRefresh:(_root:string,_entry:string,_kernels:readonly string[],_environment:NodeJS.ProcessEnv,check?:boolean)=>{writeFileSync(process.env.FIXTURE_GROUP!,check?"check":"publish");return process.pid;}}:{}})'),
 ('with the settle window `FIXTURE_SETTLE` names in milliseconds)','with the settle window `FIXTURE_SETTLE` and the slot of the publication clock `FIXTURE_CLOCK` name in milliseconds; `FIXTURE_GROUP` names a file that takes what the start asked of the group worker)'))
t=open(S+'tree/'+D+'🟦️.test.ts',encoding='utf8').read()
t=t.replace('import{existsSync,mkdirSync,rmSync,writeFileSync}','import{existsSync,mkdirSync,readFileSync,rmSync,writeFileSync}')
t+="""
test("a real command on the server runs the published tools, says so in both languages and asks only for a check; when the slot is over it asks for the publication, and another machine never waits",async()=>{
 const script=join(here,"../🧫️fixtures/📜️trampoline.ts"),clean=Object.fromEntries(Object.entries(process.env).filter(([name])=>!name.startsWith("SEMIO_SEALED_")&&!["SEMIO_LANGUAGE","LANG","LANGUAGE","LC_ALL","LC_MESSAGES","SEMIO_REPO_IMPLEMENTATION","SEMIO_REPO_SEAL","SEMIO_STALE_REEXEC"].includes(name)));
 for(const[origin,every,asked,waits]of[["g7-server",EVERY,"check",true],["g7-server",1,"publish",false],["g7-m21",EVERY,"publish",false]]as const){
  const root=workspace(origin),group=join(root,"asked.txt"),run=(extra:Record<string,string>={})=>spawnSync(process.execPath,[script,"x"],{encoding:"utf8",env:{...clean,FIXTURE_ROOT:root,SEMIO_REPO_SEAL:"sealed",...extra}});
  expect(run().stdout).toBe("DOOR A x\\n");
  const store=sealedEntryOfV1(root,fixtureEntryV1,policy),pointer=readSealedPointerV1(store)!;writeSealedFileV1(store.pointer,JSON.stringify({...pointer,promotedAtMs:pointer.promotedAtMs-200000}));
  await rest();setFixtureTreeV1(root,"B");await rest();
  const got=run({FIXTURE_PROMOTION:"explicit",FIXTURE_SETTLE:"1",FIXTURE_CLOCK:String(every),FIXTURE_GROUP:group}),name=origin+" "+every;
  expect([got.status,got.stdout],name).toEqual([0,"DOOR A x\\n"]);
  expect([got.stderr.includes("this command runs the tools published at"),got.stderr.includes("Dieser Befehl läuft mit den um")],name+" "+got.stderr).toEqual([waits,waits]);
  if(waits)expect(got.stderr).toContain("tool/helper.ts");
  expect(existsSync(group)?readFileSync(group,"utf8"):undefined,name+" "+got.stderr).toBe(asked);
 }
},60000);
"""
put(D+'🟦️.test.ts',t)
json.dump({"version":1,"id":N,"lane":"agent","title":"The group server publishes its tools once per half hour of the clock and checks every change at once","after":[],"bases":bases,"deletes":[]},open(S+'stage.json','w'),ensure_ascii=False,indent=2);print(len(bases),'files')
