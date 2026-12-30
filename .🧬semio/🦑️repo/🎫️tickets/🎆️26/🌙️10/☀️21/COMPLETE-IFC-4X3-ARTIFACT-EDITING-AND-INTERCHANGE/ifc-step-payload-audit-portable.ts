/** 🧪 Diagnostic-only separate snapshot/geometry messages; not a shipping protocol. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative,resolve} from "node:path";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts"),worker=join(root,"edition-worker.ts"),scope="ifc-step-payload-diagnostic";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
let w=readFileSync(worker,"utf8");assert.equal(hash(w),"bbca7e8843502f965af88b9ef0fdec2c61f55dc4bc6fd3c2a8594e292dd40fa7");
const old='        worker.postMessage({kind:"ifc4x3-preview",...result});';
const replacement=`        const mode=(data as unknown as {auditMode?:string}).auditMode;
        if(mode==="split"||mode==="combined"){
          const send=(part:string,payload:unknown)=>{
            worker.postMessage({kind:"audit-pre",part,absolute:performance.timeOrigin+performance.now()} as never);
            const started=performance.now();
            worker.postMessage(payload as never);
            worker.postMessage({kind:"audit-sent",part,ms:performance.now()-started} as never);
          };
          if(mode==="split"){
            send("snapshot",{kind:"audit-snapshot",snapshot:result.snapshot});
            send("geometry",{kind:"audit-geometry",geometry:result.geometry});
          }else send("combined",{kind:"ifc4x3-preview",...result});
          worker.postMessage({kind:"audit-done"} as never);
        }else worker.postMessage({kind:"ifc4x3-preview",...result});`;
assert.equal(w.split(old).length,2);w=w.replace(old,replacement);
export const updates=new Map([[worker,w]]);
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file),before:hash(readFileSync(file)),after:hash(result),bytes:Buffer.byteLength(result)}));
