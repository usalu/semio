/** 🧪 Diagnostic-only deep freeze after parse; not an ownership guarantee. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative} from "node:path";
import {app,geometry,ownershipUpdates} from "./ifc-step-geometry-ownership-overlay.ts";
const root=dirname(app);export {app};
export const html=join(root,"index.html"),build=join(root,"build.ts"),scope="ifc-step-frozen-diagnostic";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
export const updates=ownershipUpdates();
const input=updates.get(geometry)!;
const before="      const snapshot=await parseIfc4x3Step(source,control);";
const after=before+`\n      const auditStack:unknown[]=[snapshot];let auditWork=0;
      while(auditStack.length){
        if(auditWork++%(control.batchSize??256)===0)await ifcCheckpoint(control,"audit-freeze",auditWork,0);
        const item=auditStack.pop();
        if(item===null||typeof item!=="object"||Object.isFrozen(item))continue;
        for(const child of Object.values(item))if(child&&typeof child==="object")auditStack.push(child);
        Object.freeze(item);
      }`;
assert.equal(input.split(before).length,2);
updates.set(geometry,input.replace(before,after));
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file),before:hash(readFileSync(file)),after:hash(result),bytes:Buffer.byteLength(result)}));
