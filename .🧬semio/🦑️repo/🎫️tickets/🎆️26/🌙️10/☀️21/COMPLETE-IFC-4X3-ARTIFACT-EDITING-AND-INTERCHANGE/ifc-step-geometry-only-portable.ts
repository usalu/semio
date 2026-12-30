/** 🧪 Compose a non-release geometry-only diagnostic against exact R285. */
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join,relative,resolve} from "node:path";
import {diagnosticApp,diagnosticEdition,diagnosticWorker} from "./ifc-step-geometry-only-diagnostic.ts";
const root=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype");
export const app=join(root,"app.ts"),html=join(root,"index.html"),build=join(root,"build.ts"),scope="ifc-step-geometry-only-diagnostic";
export const hash=(value:string|Buffer)=>createHash("sha256").update(value).digest("hex");
const edition=join(root,"edition.ts"),worker=join(root,"edition-worker.ts");
const expected=new Map([[app,"d09622f0c3a3ffd8253da50be8d6c823a60b4768554e6a9e77259edfe3c097ee"],[edition,"681cdce3806706530a939ced714b3b213349ab63b70caec7a388a86f0ed321fb"],[worker,"bbca7e8843502f965af88b9ef0fdec2c61f55dc4bc6fd3c2a8594e292dd40fa7"]]);
for(const [file,pin] of expected)assert.equal(hash(readFileSync(file)),pin,file);
export const updates=new Map([[app,diagnosticApp(readFileSync(app,"utf8"))],[edition,diagnosticEdition(readFileSync(edition,"utf8"))],[worker,diagnosticWorker(readFileSync(worker,"utf8"))]]);
export const plan=[...updates].map(([file,result])=>({file:relative(process.cwd(),file),before:hash(readFileSync(file)),after:hash(result),bytes:Buffer.byteLength(result)}));
