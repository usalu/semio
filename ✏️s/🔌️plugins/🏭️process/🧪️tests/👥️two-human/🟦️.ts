/** 👥️ Process step state witnessed through the mounted Artifact and Inspection panels. */
type Step = Readonly<{ index: number; id: string; kind: string }>;
type Stage = "initial" | "after-a" | "after-b" | "after-a-undo" | "after-b-undo" | "after-b-redo" | "reload";
type Ui = { observe(selector: string, attributes: readonly string[], readText?: boolean): Promise<readonly { text: string; visible: boolean; attributes: Readonly<Record<string, string | null>> }[]>; click(selector: string): Promise<void> };
type Context = { spaceId: string; documentId: string; locale: "en" | "de"; signal: AbortSignal; a: Ui; b: Ui };
const equal = (a: readonly Step[], b: readonly Step[]) => JSON.stringify(a) === JSON.stringify(b);

/** ⚖️ Checks indexed typed projections and the edit's required new identity. */
export function processStepTransitionV1(stage: Stage, before: readonly Step[], a: readonly Step[], b: readonly Step[]): boolean {
 if (!equal(a,b) || a.some((step,index)=>step.index!==index||!/^step-[a-z0-9-]+$/u.test(step.id)||step.kind!=="Cut") || new Set(a.map(step=>step.id)).size!==a.length) return false;
 if (stage==="initial") return a.length===0;
 if (stage==="after-a" || stage==="after-b") return a.length===before.length+1 && before.every(step=>a.some(next=>next.id===step.id)) && a.filter(step=>!before.some(previous=>previous.id===step.id)).length===1;
 if (stage==="after-a-undo" || stage==="after-b-undo") return a.length===before.length-1 && a.every(step=>before.some(previous=>previous.id===step.id));
 return stage==="after-b-redo" ? a.length===1 && before.length===0 : stage==="reload" && equal(a,before);
}

const windowSelector = '[data-tree-window-key="process3d-play-document.steps"]';
const kindText = { en: /\bKind:\s*(Cut|Drill|Attach)\b(?!\s*\()/u, de: /\bArt:\s*(Schnitt|Bohrung|Anbau)\b(?!\s*\()/u };
const kinds = new Map([["Cut", "Cut"], ["Drill", "Drill"], ["Attach", "Attach"], ["Schnitt", "Cut"], ["Bohrung", "Drill"], ["Anbau", "Attach"]]);

/** 🔎️ Reads each selected step's typed identity from the localized inspection panel. */
export async function readProcessSteps(ui: Ui, signal: AbortSignal, locale: Context["locale"]): Promise<Step[]> {
 signal.throwIfAborted();
 await ui.click('[id="framework.panel.artifact"]');
 const windows=await ui.observe(windowSelector,["data-tree-window-total","data-tree-window-offset","data-tree-window-length"],false);
 if(windows.length!==1||!windows[0]!.visible)throw Error("Process timeline is not visible");
 const raw=["data-tree-window-total","data-tree-window-offset","data-tree-window-length"].map(key=>windows[0]!.attributes[key]);
 if(raw.some(value=>value===null||value===undefined||!/^\d+$/u.test(value)))throw Error("Process timeline has no valid window bounds");
 const [total,offset,length]=raw.map(Number) as [number,number,number];
 if(!Number.isSafeInteger(total)||total<0||total>3||offset!==0||length!==total)throw Error("Process timeline is not completely materialized");
 const steps:Step[]=[];
 for(let index=0;index<total;index++){
  signal.throwIfAborted();
  await ui.click(`${windowSelector} [data-tree-window-row="${index}"]`);
  await ui.click('[id="framework.panel.inspection"]');
  const inspector=await ui.observe('[data-tree-window-key="process3d-play-inspector.step"]',[],true);
  const text=inspector.filter(row=>row.visible).map(row=>row.text).join(" ").replace(/\s+/gu," ");
  const id=/\bID:\s*(step-[a-z0-9-]+)(?=\s|$)/u.exec(text)?.[1];
  const kind=kinds.get(kindText[locale].exec(text)?.[1]??"");
  if(!id||!kind)throw Error("Process inspector did not expose a typed step id and kind");
  steps.push({index,id,kind});
  if(index+1<total)await ui.click('[id="framework.panel.artifact"]');
 }
 return steps;
}

/** 🔬️ Produces one scoped, ordered Process witness for every edit checkpoint. */
export function createEditWitness(){
 let previous:Step[]=[],first="",second="";const order:Stage[]=["initial","after-a","after-b","after-a-undo","after-b-undo","after-b-redo","reload"];let cursor=0;
 return {id:"Process Add Step state converges",async observe(stage:Stage,context:Context){
  if(order[cursor]!==stage)throw Error("Process witness checkpoint order mismatch");
  const deadline=Date.now()+30_000;let last="";
  while(Date.now()<deadline){
   context.signal.throwIfAborted();
   try{
    const [a,b]=await Promise.all([readProcessSteps(context.a,context.signal,context.locale),readProcessSteps(context.b,context.signal,context.locale)]);
    if(!processStepTransitionV1(stage,previous,a,b))throw Error("Process step transition mismatch");
    if(stage==="after-a")first=a[0]!.id;
    if(stage==="after-b")second=a.find(step=>step.id!==first)!.id;
    if(stage==="after-a-undo"&&a[0]?.id!==second)throw Error("Undo removed the other actor's step");
    if(stage==="after-b-redo"&&a[0]?.id!==second)throw Error("Redo did not restore the second actor's step");
    previous=a.map(step=>({...step}));cursor++;return {a,b};
   }catch(error){last=String(error);}
   await new Promise(resolve=>setTimeout(resolve,200));
  }
  throw Error(`Process witness ${stage} failed: ${last}`);
 }};
}


type ReconnectStage = "initial" | "offline" | "caught-up" | "after-reconnect";
/** 🔌️ Checks typed identities across a disconnected reader and the two authors. */
export function processReconnectTransitionV1(stage: ReconnectStage, before: readonly Step[], a: readonly Step[], b: readonly Step[]): boolean {
 const valid = (steps: readonly Step[]) => steps.every((step,index)=>step.index===index&&/^step-[a-z0-9-]+$/u.test(step.id)&&step.kind==="Cut") && new Set(steps.map(step=>step.id)).size===steps.length;
 const added = (steps: readonly Step[]) => steps.length===before.length+1 && before.every(step=>steps.some(next=>next.id===step.id)) && steps.filter(step=>!before.some(previous=>previous.id===step.id)).length===1;
 if(!valid(before)||!valid(a)||!valid(b))return false;
 if(stage==="initial")return before.length===0&&a.length===0&&equal(a,b);
 if(stage==="offline")return equal(a,before)&&added(b);
 if(stage==="caught-up")return equal(a,before)&&equal(a,b);
 return stage==="after-reconnect"&&equal(a,b)&&added(a);
}

/** 🔬️ Records typed Process state before, during and after transport loss. */
export function createReconnectWitness(){
 let previous:Step[]=[],cursor=0;const order:ReconnectStage[]=["initial","offline","caught-up","after-reconnect"];
 return {id:"Process Add Step reconnects",async observe(stage:ReconnectStage,context:Context){
  if(order[cursor]!==stage)throw Error("Process reconnect checkpoint order mismatch");
  const deadline=Date.now()+30_000;let last="";
  while(Date.now()<deadline){
   context.signal.throwIfAborted();
   try{
    const [a,b]=await Promise.all([readProcessSteps(context.a,context.signal,context.locale),readProcessSteps(context.b,context.signal,context.locale)]);
    if(!processReconnectTransitionV1(stage,previous,a,b))throw Error("Process reconnect transition mismatch");
    previous=(stage==="offline"?b:a).map(step=>({...step}));cursor++;return {a,b};
   }catch(error){last=String(error);}
   await new Promise(resolve=>setTimeout(resolve,200));
  }
  throw Error(`Process reconnect witness ${stage} failed: ${last}`);
 }};
}
