/** 🧪 Diagnostic-only R285 markers; never release this source map. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative,resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts"),worker=join(root,"edition-worker.ts"),scope="ifc-step-trace-diagnostic";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const once=(text:string,old:string,next:string)=>{assert.equal(text.split(old).length,2,old);return text.replace(old,()=>next)};
let a=readFileSync(app,"utf8"),w=readFileSync(worker,"utf8");
assert.equal(hash(a),"d09622f0c3a3ffd8253da50be8d6c823a60b4768554e6a9e77259edfe3c097ee");
assert.equal(hash(w),"bbca7e8843502f965af88b9ef0fdec2c61f55dc4bc6fd3c2a8594e292dd40fa7");
const rows=[
 '    const { entities, entityOrder, entitiesByGlobalId, hasTextureMaps, hasGrid, openingHosts, slabOpenings } = await prepareEntities(snapshot, previewControl);',
 '    const prismStoreys = await preparePrismStoreys(snapshot, previewControl);',
 '    const {view:placed,products}=prepared\n      ? await finishPlacedPreview(snapshot,prepared.geometry,hasTextureMaps,previewControl)\n      : await preparePlacedPreview(snapshot,hasTextureMaps,previewControl);',
 '    publishOpen({ source, placed, entities, entityOrder, entitiesByGlobalId, hasTextureMaps, hasGrid, openingHosts, slabOpenings, fileName: snapshot.header.fileName, productMeshes: products, prismStoreys, original, filename, binding }, draft?.commands ?? []);',
];
for(const [i,row] of rows.entries())a=once(a,row,'    performance.mark("ifc-audit-'+i+'-start");\n'+row+'\n    performance.mark("ifc-audit-'+i+'-end");');
const target='        worker.postMessage({kind:"ifc4x3-preview",...result});';
w=once(w,target,'        worker.postMessage({kind:"progress",phase:"ifc-audit-pre-post",completed:performance.timeOrigin+performance.now(),total:0});\n'+target);
export const updates=new Map([[app,a],[worker,w]]);
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file),before:hash(readFileSync(file)),after:hash(result),bytes:Buffer.byteLength(result)}));
