import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,dirname} from "node:path";
import {plugin} from "bun";
import {realIntegrationUpdates} from "./ifc4-real-edit-integration.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc"),proto=resolve(root,"🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const paths={owner:resolve(root,"🏅️standards/4️⃣4/🪆️subsets/✳️any/🚪️io/name-owner.ts"),edition:resolve(proto,"edition.ts"),worker:resolve(proto,"edition-worker.ts"),panel:resolve(proto,"earlier-property-panel.ts"),app:resolve(proto,"app.ts")};
const one=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("noop anchor "+a);return s.replace(a,()=>b)};
export function realNoopUpdates():Map<string,string>{
 const updates=realIntegrationUpdates(),appSource=readFileSync(paths.app,"utf8");if(createHash("sha256").update(appSource).digest("hex")!=="f274a0823736934952f37709546cb6b90a6ffe2679bb5f6b7a87f2ba4d586238")throw Error("noop app preimage");
 let owner=updates.get(paths.owner)!,edition=updates.get(paths.edition)!,worker=updates.get(paths.worker)!,panel=updates.get(paths.panel)!,app=appSource;
 owner=one(owner,'type PrivateScalarChange={kind:"property-scalar";id:bigint;product:bigint;set:bigint;relation:bigint;property:bigint;slot:number;value:PrivateScalarValue};','type PrivateScalarChange={kind:"property-scalar";id:bigint;product:bigint;set:bigint;relation:bigint;property:bigint;slot:number;value:PrivateScalarValue;unchanged?:true};');
 owner=one(owner,'if(captured!==this.#snapshot)throw Error("ifc.label.stale");const event:PrivateScalarEvent=',`if(captured!==this.#snapshot)throw Error("ifc.label.stale");if(value.kind==="real"&&proof.value.kind==="real"&&Object.is(Number(value.value),Number(proof.value.value)))return{kind:"property-scalar",id:request.property,product:request.product,set:request.set,relation:request.relation,property:request.property,slot:proof.slot,value,unchanged:true};const event:PrivateScalarEvent=`);
 edition=one(edition,'slot:number;value:PrivateScalarValue} | {kind:"property"','slot:number;value:PrivateScalarValue;unchanged?:true} | {kind:"property"');
 panel=one(panel,'slot:number;value:EarlierScalarValue};','slot:number;value:EarlierScalarValue;unchanged?:true};');
 worker=one(worker,'if ("kind" in applied && applied.kind === "property-scalar") scalarChanges.set(applied.id,{slot:applied.slot,value:applied.value});','if ("kind" in applied && applied.kind === "property-scalar") {if(!applied.unchanged)scalarChanges.set(applied.id,{slot:applied.slot,value:applied.value});}');
 worker=one(worker,'    opened.record(applied);','    if("kind" in applied&&applied.kind==="property-scalar"&&applied.unchanged)throw Error("ifc.scalar.noop-replay");\n    opened.record(applied);');
 edition=one(edition,'    this.#edits.push(edit);\n    this.#state = response.state;',`    const noOp="kind" in response.change&&response.change.kind==="property-scalar"&&response.change.unchanged===true;
    if(noOp){if(edit.kind!=="setPrivateScalar"||edit.value.kind!=="real"||response.state.revision!==this.#state!.revision||response.state.canUndo!==this.#state!.canUndo||response.state.canRedo!==this.#state!.canRedo){this.#closeWorker();throw Error("ifc.scalar.acknowledgement")}}
    else {if(edit.kind==="setPrivateScalar"&&edit.value.kind==="real"&&response.state.revision===this.#state!.revision){this.#closeWorker();throw Error("ifc.scalar.acknowledgement")}this.#edits.push(edit);}
    this.#state = response.state;`);
 app=one(app,'if(!("kind" in applied)||applied.kind!=="property-scalar")throw Error("ifc.scalar.stale");result=applied;showEditionEdit(current,applied,edit);','if(!("kind" in applied)||applied.kind!=="property-scalar")throw Error("ifc.scalar.stale");result=applied;if(!applied.unchanged)showEditionEdit(current,applied,edit);');
 panel=one(panel,'reset("applied");renderSettled();try{onCommit({owner:captured,revision:expected,edit,change});}', 'reset("applied");renderSettled();if(change.kind==="property-scalar"&&change.unchanged)return;try{onCommit({owner:captured,revision:expected,edit,change});}');
 for(const [key,text] of Object.entries({owner,edition,worker,panel,app}))updates.set(paths[key as keyof typeof paths],text);
 return updates;
}
export function register(){const updates=realNoopUpdates();plugin({name:"ifc4-real-noop",setup(build){for(const [path,contents] of updates){const filter=new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");build.onLoad({filter},()=>({contents,loader:"ts",resolveDir:dirname(path)}))}}})}
