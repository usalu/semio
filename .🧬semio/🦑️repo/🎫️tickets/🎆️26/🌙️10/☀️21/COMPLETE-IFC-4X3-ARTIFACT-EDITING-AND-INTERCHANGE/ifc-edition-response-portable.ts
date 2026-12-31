/** 🛟 Guards the earlier-edition session and companion reply envelopes. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {join,relative} from "node:path";
import {root} from "./ifc-straight-sectioned-solid-fixture.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";

const directory=join(root,"🧪️prototype");
const file=join(directory,"edition.ts");
const app=join(directory,"app.ts");
const appBefore="60542319e8e240530c05d6601142ed13398867e55f25b95dce58b352b23cc88a";
const hash=(text:string)=>createHash("sha256").update(text).digest("hex");
const before="cf172dd77dc3fb8c641feb39ae11e919e125fde94dbb1f5acdfe67d2415b4a16";
const replace=(text:string,anchor:string,result:string)=>{
  assert.equal(text.split(anchor).length,2,"Edition response guard anchor drift");
  return text.replace(anchor,()=>result);
};

export function applyEditionResponseGuards(source:string){
  const response='type EditionResponse = Exclude<EditionMessage, { kind: "progress" | "error" }>;';
  let output=replace(source,response,response+`

/** 📮 A worker returned data that could not satisfy the active request. */
export class IfcEditionResponseError extends Error{
  constructor(){super("Invalid IFC edition worker response");this.name="IfcEditionResponseError"}
}

type EditionSessionRequest=Exclude<EditionRequest,{kind:"detect-ready"|"detect"|"ifc4x3-preview"|"ifc4x3-ack"|"selected-source"}>;

const editionSessionReplies={
  "prepare-column-depth-history":["column-depth-history-prepared","column-depth-prepared"],
  "prepare-column-depth":["column-depth-prepared"],
  "commit-column-depth":["edited"],
  open:["opened"],
  edit:["edited"],
  export:["exported"],
  spatial:["spatial"],
  "occurrence-material-inspection":["occurrence-material"],
  "inherited-material-inspection":["inherited-material"],
  "type-layer-inspection":["type-layer-display"],
  "type-material-display":["type-material-display"],
  "type-material-inspection":["type-material-eligibility"],
  "layer2-inspection":["layer-usage"],
  "material-inspection":["material-eligibility"],
  properties:["properties"],
  "type-property-eligibility":["type-property-eligibility"],
  "property-eligibility":["property-eligibility"],
  "property-scalar-eligibility":["property-scalar-eligibility"],
} as const satisfies Record<EditionSessionRequest["kind"],readonly EditionResponse["kind"][]>;

const editionRecord=(value:unknown):value is Record<string,unknown>=>!!value&&typeof value==="object"&&!Array.isArray(value);
const editionProgress=(value:Extract<EditionMessage,{kind:"progress"}>)=>
  typeof value.phase==="string"&&Number.isFinite(value.completed)&&value.completed>=0&&Number.isFinite(value.total)&&value.total>=0;
const editionState=(value:unknown):value is EditionEditState=>
  editionRecord(value)&&typeof value.revision==="string"&&value.revision.length>0&&typeof value.canUndo==="boolean"&&typeof value.canRedo==="boolean";
const editionPreview=(value:unknown):value is EditionPreview=>
  editionRecord(value)&&Array.isArray(value.entities)&&Array.isArray(value.meshes)&&Array.isArray(value.findings)&&typeof value.limited==="boolean";

function validEditionReply(request:EditionSessionRequest,data:EditionResponse):boolean{
  const kinds:readonly string[]=editionSessionReplies[request.kind];
  if(!kinds.includes(data.kind))return false;
  switch(data.kind){
    case "opened":return editionState(data.state)&&(data.preview===undefined?request.kind!=="open"||!request.preview:editionPreview(data.preview));
    case "edited":return editionState(data.state)&&editionRecord(data.change)&&(
      ("kind" in data.change&&data.change.kind==="header")||
      ("kind" in data.change&&data.change.kind==="fork-property")||
      ("id" in data.change&&typeof data.change.id==="bigint")
    );
    case "exported":return data.file instanceof Blob;
    case "column-depth-prepared":return editionRecord(data.scene)&&Array.isArray(data.scene.meshes);
    default:return true;
  }
}
`);
  const old=source.split("\n").find(line=>line.includes('worker.onmessage=({data}:MessageEvent<EditionMessage>)=>{if(data.kind==="progress")')&&line.includes("ifc.selected.stale"));
  assert.ok(old,"Missing companion reply handler");
  output=replace(output,old,`      worker.onmessage=({data}:MessageEvent<EditionMessage>)=>{
        if(!editionRecord(data)){finish(new IfcEditionResponseError());return}
        if(data.kind==="progress"){
          if(!editionProgress(data)){finish(new IfcEditionResponseError());return}
          try{control.progress?.(data)}catch(error){finish(error)}
          return;
        }
        if(data.kind==="error"){finish(typeof data.message==="string"?Error(data.message):new IfcEditionResponseError());return}
        if(data.kind!=="selected-source"||data.product!==product||data.revision!==revision||data.requestId!==requestId||this.#generation!==generation||this.#state?.revision!==revision||this.#edits.length!==editCount){
          finish(Error("ifc.selected.stale"));return;
        }
        if(!editionPreview(data.preview)){finish(new IfcEditionResponseError());return}
        finish(undefined,data.preview);
      };`);
  output=replace(output,"#request(request: EditionRequest, control:","#request(request: EditionSessionRequest, control:");
  const oldRequest=`        if (data.kind === "progress") {
          try { control.progress?.(data); }
          catch (failure) { fail(failure); }
          return;
        }
        settled = true;
        dispose();
        if (data.kind === "error") reject(data.encoding ? new IfcUtf8Error() : new Error(data.message));
        else resolve(data);`;
  return replace(output,oldRequest,`        const invalid=()=>fail(new IfcEditionResponseError());
        if(!editionRecord(data)){invalid();return}
        if(data.kind==="progress"){
          if(!editionProgress(data)){invalid();return}
          try{control.progress?.(data)}catch(failure){fail(failure)}
          return;
        }
        if(data.kind==="error"){
          if(typeof data.message!=="string"||(data.encoding!==undefined&&typeof data.encoding!=="boolean")){invalid();return}
          settled=true;
          dispose();
          reject(data.encoding?new IfcUtf8Error():new Error(data.message));
          return;
        }
        if(!validEditionReply(request,data)){invalid();return}
        settled=true;
        dispose();
        resolve(data);`);
}

export function applyEditionResponseLocale(source:string){
  let output=replace(source,"IfcEditionDetectError, IfcWorkerUnavailableError, EditionSession","IfcEditionDetectError, IfcEditionResponseError, IfcWorkerUnavailableError, EditionSession");
  const unavailable='      else if (failure instanceof IfcWorkerUnavailableError) setStatus("error", locale === "de" ? "Der IFC-Worker ist nicht verfügbar." : "The IFC worker is unavailable.");';
  output=replace(output,unavailable,unavailable+'\n      else if (failure instanceof IfcEditionResponseError) setStatus("error", locale === "de" ? "Der IFC-Worker hat ungültig geantwortet. Bitte erneut versuchen." : "The IFC worker returned an invalid response. Try again.");');
  const failure='+(error instanceof Error?error.message:String(error));}\n }).finally(()=>{';
  return replace(output,failure,'+(error instanceof IfcEditionResponseError?(locale==="de"?"Ungültige Antwort vom Vorschau-Worker. Bitte erneut versuchen.":"Invalid preview worker response. Try again."):error instanceof Error?error.message:String(error));}\n }).finally(()=>{');
}

const source=readFileSync(file,"utf8");
assert.equal(hash(source),before,"Edition response baseline changed");
const output=applyEditionResponseGuards(source);
const appSource=readFileSync(app,"utf8");
assert.equal(hash(appSource),appBefore,"Edition response locale baseline changed");
const localized=applyEditionResponseLocale(appSource);
export const updates=new Map([[file,output],[app,localized]]);
export const plan=[[file,before,output],[app,appBefore,localized]].map(([path,preimage,text])=>({file:relative(process.cwd(),path!),before:preimage!,after:hash(text!),bytes:Buffer.byteLength(text!)}));

if(import.meta.main)await standaloneReleaseCommand({
  app:join(directory,"app.ts"),html:join(directory,"index.html"),build:join(directory,"build.ts"),
  scope:"ifc-standalone-edition-response-recovery",updates,plan,planFile:"ifc-standalone-r335-plan.json",
});
