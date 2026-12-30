import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {resolve,dirname} from "node:path";
import {plugin} from "bun";
import {realOwnerUpdates,files as owned} from "./ifc4-real-edit-owner-overlay.ts";
const base=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
const paths={ui:resolve(base,"earlier-property-scalar-ui.ts"),panel:resolve(base,"earlier-property-panel.ts"),edition:resolve(base,"edition.ts"),worker:resolve(base,"edition-worker.ts"),replay:resolve(base,"draft-replay.ts"),earlier:resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base/🚪️io/🪟️details/name-owner.ts")};
const hashes={ui:"aa4d7f0cf9f60767ffe8ddb2d747a56b09e64cc115b802dcbf0a6c0ac55ac444",panel:"d74c0c063a5aef750c9684b5e5f08cb6b167b4fa6a323a48a91a673e49fa54bc",edition:"9d980b6262d929c5c16f27cc86d59ddd3caf06b73209dcaf191c1460f0ecdc04",worker:"6c52a1ee03e91cd73a6891cc19a41c62cb7e15e173250cf504ba6712aca57426",replay:"661877cff5d33661cf7681cce37b8a6c232c614e8081ff4dce352365f52bc229",earlier:"4eded66495e1b90dcde4f3cafee2ed3025f97d8a6fb9a20754d0802a52fa7491"};
const one=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("integration anchor "+a);return s.replace(a,()=>b)};
export function realIntegrationUpdates():Map<string,string>{
 const updates=realOwnerUpdates(),sources={} as Record<keyof typeof paths,string>;
 for(const key of Object.keys(paths) as (keyof typeof paths)[]){const s=readFileSync(paths[key],"utf8");if(createHash("sha256").update(s).digest("hex")!==hashes[key])throw Error("integration preimage "+key);sources[key]=s;}
 let {ui,panel,edition,worker,replay,earlier}=sources,owner=updates.get(owned.owner)!;
 ui='import {validatePrivateScalar} from "../../../../../🔎️details/✏️edit/private_label.ts";\n'+ui;
 ui=one(ui,'|{kind:"text";value:string};','|{kind:"text";value:string}|{kind:"real";value:string};');
 ui=one(ui,' if(type==="IFCTEXT")',' if(type==="IFCREAL"){try{return validatePrivateScalar({kind:"real",value:input})}catch{return null}}\n if(type==="IFCTEXT")');
 const union='"IFCBOOLEAN"|"IFCLOGICAL"|"IFCINTEGER"|"IFCTEXT"',newUnion=union+'|"IFCREAL"';
 for(const key of ["panel","edition","worker","earlier"] as const){let s=({panel,edition,worker,earlier})[key];if(!s.includes(union))throw Error("missing union "+key);s=s.replaceAll(union,newUnion);if(key==="panel")panel=s;else if(key==="edition")edition=s;else if(key==="worker")worker=s;else earlier=s}
 owner=one(owner,union,newUnion);
 panel=one(panel,'row.value.type==="IFCINTEGER"||row.value.type==="IFCTEXT"','row.value.type==="IFCINTEGER"||row.value.type==="IFCTEXT"||row.value.type==="IFCREAL"');
 panel=one(panel,'numberField.hidden=kind!=="IFCINTEGER"','numberField.hidden=kind!=="IFCINTEGER"&&kind!=="IFCREAL"');
 panel=one(panel,'number.inputMode="numeric"','number.inputMode=kind==="IFCREAL"?"decimal":"numeric"');
 edition=one(edition,'expected!=="IFCINTEGER"&&expected!=="IFCTEXT"','expected!=="IFCINTEGER"&&expected!=="IFCTEXT"&&expected!=="IFCREAL"');
 edition=one(edition,'expected==="IFCTEXT"?"text":"integer"','expected==="IFCTEXT"?"text":expected==="IFCREAL"?"real":"integer"');
 worker=one(worker,'expected!=="IFCINTEGER"&&expected!=="IFCTEXT"','expected!=="IFCINTEGER"&&expected!=="IFCTEXT"&&expected!=="IFCREAL"');
 replay=one(replay,'record.kind==="text"&&typeof record.value==="string"?parseScalarDraft("IFCTEXT",record.value):null','record.kind==="text"&&typeof record.value==="string"?parseScalarDraft("IFCTEXT",record.value):record.kind==="real"&&typeof record.value==="string"?parseScalarDraft("IFCREAL",record.value):null');
 earlier=one(earlier,'const value=validatePrivateScalar(request.value),captured=this.#snapshot,graph=','const value=validatePrivateScalar(request.value);if(value.kind==="real")throw Error("ifc.scalar.type");const captured=this.#snapshot,graph=');
 updates.set(owned.owner,owner);for(const [key,text] of Object.entries({ui,panel,edition,worker,replay,earlier}))updates.set(paths[key as keyof typeof paths],text);
 return updates;
}
export function register(){const updates=realIntegrationUpdates();plugin({name:"ifc4-real-integration",setup(build){for(const [path,contents] of updates){const filter=new RegExp("^"+path.replace(/[.*+?^${}()|[\]\\]/g,"\\$&")+"$");build.onLoad({filter},()=>({contents,loader:"ts",resolveDir:dirname(path)}))}}})}
