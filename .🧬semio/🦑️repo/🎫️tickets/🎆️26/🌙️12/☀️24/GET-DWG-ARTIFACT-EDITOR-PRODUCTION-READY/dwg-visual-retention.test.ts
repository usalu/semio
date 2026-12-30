import {test,expect} from "bun:test";
import Ajv from "ajv";
import {mkdir,mkdtemp,readFile,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {createVisualReceipt,writeVisualReceipt,retainVisualProof,completeVisualStage,assertVerifiedPreview} from "./dwg-visual-retention.mjs";
import receipt from "./dwg-visual-receipt.json";
const generated=join(import.meta.dir,"🗑️generated");
const schema={type:"object",additionalProperties:false,required:["version","nonce","origin","kind"],properties:{version:{const:1},nonce:{type:"string",pattern:"^[0-9a-f]{32}$"},origin:{type:"string",pattern:"^http://(127\\.0\\.0\\.1|localhost):[0-9]+$"},kind:{const:"dwg-visual-round-trip"}}};
test("neutral receipt shape is independently validated",()=>{const v=new Ajv().compile(schema);expect(v(receipt)).toBe(true);expect(v({...receipt,version:2})).toBe(false);expect(v({...receipt,extra:true})).toBe(false)});
test("retains only the fresh matching receipt via a same-volume move",async()=>{
 await mkdir(generated,{recursive:true});const root=await mkdtemp(join(generated,"visual-test-"));
 try{const candidate=join(root,"candidate"),preview=join(candidate,"v");await mkdir(preview,{recursive:true});await writeFile(join(preview,"index.html"),"original");
 const run=await createVisualReceipt(root,"http://127.0.0.1:12345");
 expect(await retainVisualProof({...run,preview,generated:root,signal:new AbortController().signal})).toBeUndefined();
 await writeVisualReceipt(run);
 const proof=await retainVisualProof({...run,preview,generated:root,signal:new AbortController().signal});
 expect(proof).toMatch(/proof-/);expect(await readFile(join(proof!,"v","index.html"),"utf8")).toBe("original");expect(await Bun.file(join(preview,"index.html")).exists()).toBe(false);
 }finally{await rm(root,{recursive:true,force:true})}
});
test("rejects forged, reused and cancelled receipts without moving preview",async()=>{
 await mkdir(generated,{recursive:true});const root=await mkdtemp(join(generated,"visual-test-"));
 try{const preview=join(root,"candidate","v");await mkdir(preview,{recursive:true});await writeFile(join(preview,"index.html"),"original");const run=await createVisualReceipt(root,"http://127.0.0.1:12345");
 await writeFile(run.receiptPath,JSON.stringify({...receipt,nonce:run.nonce,origin:"http://127.0.0.1:54321"}));await expect(retainVisualProof({...run,preview,generated:root,signal:new AbortController().signal})).rejects.toThrow();
 await rm(run.receiptPath);await writeVisualReceipt(run);await expect(writeVisualReceipt(run)).rejects.toThrow();
 const abort=new AbortController();abort.abort(Error("cancelled"));await expect(retainVisualProof({...run,preview,generated:root,signal:abort.signal})).rejects.toThrow("cancelled");
 expect(await readFile(join(preview,"index.html"),"utf8")).toBe("original");
 }finally{await rm(root,{recursive:true,force:true})}
});

test("strict failure survives while closed visual preview is retained",async()=>{
 await mkdir(generated,{recursive:true});const root=await mkdtemp(join(generated,"visual-test-"));
 try{const preview=join(root,"candidate","v");await mkdir(preview,{recursive:true});await writeFile(join(preview,"index.html"),"proof");const run=await createVisualReceipt(root,"http://127.0.0.1:12345"),signal=new AbortController().signal,strict=Error("strict gate"),events:string[]=[];
 await expect(completeVisualStage({...run,preview,generated:root,signal},{verify:async()=>{await writeVisualReceipt(run);events.push("visual");throw strict},close:async()=>events.push("closed"),publish:async()=>events.push("published"),reportError:()=>events.push("error")})).rejects.toBe(strict);
 expect(events).toEqual(["visual","closed"]);const {readdir}=await import("node:fs/promises");const proof=(await readdir(root)).find(name=>name.startsWith("proof-"));expect(proof).toBeDefined();expect(await readFile(join(root,proof!,"v","index.html"),"utf8")).toBe("proof");
 }finally{await rm(root,{recursive:true,force:true})}
});

test("failure before receipt or close never retains or publishes",async()=>{
 await mkdir(generated,{recursive:true});const root=await mkdtemp(join(generated,"visual-test-"));
 try{const preview=join(root,"candidate","v");await mkdir(preview,{recursive:true});const run=await createVisualReceipt(root,"http://127.0.0.1:12345"),signal=new AbortController().signal,error=Error("previsual");let published=false;
 await expect(completeVisualStage({...run,preview,generated:root,signal},{verify:async()=>{throw error},close:async()=>{},publish:async()=>{published=true},reportError:()=>{}})).rejects.toBe(error);
 const {readdir}=await import("node:fs/promises");expect((await readdir(root)).some(name=>name.startsWith("proof-"))).toBe(false);expect(published).toBe(false);
 await writeVisualReceipt(run);await expect(completeVisualStage({...run,preview,generated:root,signal},{verify:async()=>{},close:async()=>{throw Error("close failed")},publish:async()=>{published=true},reportError:()=>{}})).rejects.toThrow("close failed");
 expect((await readdir(root)).some(name=>name.startsWith("proof-"))).toBe(false);expect(published).toBe(false);
 }finally{await rm(root,{recursive:true,force:true})}
});

test("successful strict publication makes no duplicate proof",async()=>{
 await mkdir(generated,{recursive:true});const root=await mkdtemp(join(generated,"visual-test-"));
 try{const preview=join(root,"candidate","v");await mkdir(preview,{recursive:true});const run=await createVisualReceipt(root,"http://127.0.0.1:12345"),events:string[]=[];
 const result=await completeVisualStage({...run,preview,generated:root,signal:new AbortController().signal},{verify:async()=>{await writeVisualReceipt(run);events.push("visual")},close:async()=>events.push("closed"),publish:async()=>events.push("published"),checkPreview:async()=>events.push("check"),onRetained:()=>events.push("retained"),reportError:()=>events.push("error")});
 expect(result).toBeUndefined();expect(events).toEqual(["visual","closed","published"]);const {readdir}=await import("node:fs/promises");expect((await readdir(root)).some(name=>name.startsWith("proof-"))).toBe(false);
 }finally{await rm(root,{recursive:true,force:true})}
});

test("preview verification refuses changed or extra files",async()=>{
 await mkdir(generated,{recursive:true});const root=await mkdtemp(join(generated,"visual-test-"));
 try{const preview=join(root,"v");await mkdir(preview);await writeFile(join(preview,"index.html"),"proof");const {createHash}=await import("node:crypto"),files=[{path:"index.html",bytes:5,sha256:createHash("sha256").update("proof").digest("hex")}],signal=new AbortController().signal;
 await assertVerifiedPreview(preview,files,signal);await writeFile(join(preview,"index.html"),"drift");await expect(assertVerifiedPreview(preview,files,signal)).rejects.toThrow("Preview changed");await writeFile(join(preview,"index.html"),"proof");await writeFile(join(preview,"extra.js"),"extra");await expect(assertVerifiedPreview(preview,files,signal)).rejects.toThrow("Unexpected preview file");
 }finally{await rm(root,{recursive:true,force:true})}
});

test("cancellation after visual proof closes without retaining or publishing",async()=>{
 await mkdir(generated,{recursive:true});const root=await mkdtemp(join(generated,"visual-test-"));
 try{const preview=join(root,"candidate","v");await mkdir(preview,{recursive:true});const run=await createVisualReceipt(root,"http://127.0.0.1:12345"),abort=new AbortController(),reason=Error("cancelled"),events:string[]=[];
 await expect(completeVisualStage({...run,preview,generated:root,signal:abort.signal},{verify:async()=>{await writeVisualReceipt(run);abort.abort(reason);throw reason},close:async()=>events.push("closed"),publish:async()=>events.push("published"),reportError:()=>events.push("error")})).rejects.toBe(reason);
 expect(events).toEqual(["closed"]);const {readdir}=await import("node:fs/promises");expect((await readdir(root)).some(name=>name.startsWith("proof-"))).toBe(false);
 }finally{await rm(root,{recursive:true,force:true})}
});

test("checkout failure preserves its error after a checked preview is retained",async()=>{
 await mkdir(generated,{recursive:true});const root=await mkdtemp(join(generated,"visual-test-"));
 try{const preview=join(root,"candidate","v");await mkdir(preview,{recursive:true});await writeFile(join(preview,"index.html"),"proof");const run=await createVisualReceipt(root,"http://127.0.0.1:12345"),error=Error("checkout gate"),events:string[]=[];
 await expect(completeVisualStage({...run,preview,generated:root,signal:new AbortController().signal},{verify:async()=>{await writeVisualReceipt(run);events.push("visual")},close:async()=>events.push("closed"),publish:async()=>{events.push("publish");throw error},checkPreview:async()=>events.push("check"),onRetained:()=>events.push("retained"),reportError:()=>events.push("error")})).rejects.toBe(error);
 expect(events).toEqual(["visual","closed","publish","check","retained"]);
 }finally{await rm(root,{recursive:true,force:true})}
});

test("invalid changed preview cannot be retained and does not mask strict failure",async()=>{
 await mkdir(generated,{recursive:true});const root=await mkdtemp(join(generated,"visual-test-"));
 try{const preview=join(root,"candidate","v");await mkdir(preview,{recursive:true});const run=await createVisualReceipt(root,"http://127.0.0.1:12345"),strict=Error("strict failure"),events:string[]=[];
 await expect(completeVisualStage({...run,preview,generated:root,signal:new AbortController().signal},{verify:async()=>{await writeVisualReceipt(run);throw strict},close:async()=>{},publish:async()=>events.push("published"),checkPreview:async()=>{throw Error("changed")},onRetained:()=>events.push("retained"),reportError:()=>events.push("refused")})).rejects.toBe(strict);
 expect(events).toEqual(["refused"]);const {readdir}=await import("node:fs/promises");expect((await readdir(root)).some(name=>name.startsWith("proof-"))).toBe(false);
 }finally{await rm(root,{recursive:true,force:true})}
});

test("retains the checked dry-run bytes from a separate staging tree",async()=>{
 await mkdir(generated,{recursive:true});const root=await mkdtemp(join(generated,"t-"));
 try {
   const retained=join(root,"r"),preview=join(root,"s","new");
   await mkdir(preview,{recursive:true});await mkdir(retained);await writeFile(join(preview,"index.html"),"proved");
   const {createHash}=await import("node:crypto");
   const files=[{path:"index.html",bytes:6,sha256:createHash("sha256").update("proved").digest("hex")}];
   const receipt=await createVisualReceipt(retained,"http://127.0.0.1:12345");
   await writeVisualReceipt(receipt);
   const request={...receipt,preview,generated:retained,files,signal:new AbortController().signal};
   const proof=await retainVisualProof(request);
   expect(await readFile(join(proof!,"v","index.html"),"utf8")).toBe("proved");
   expect(await readFile(join(preview,"index.html"),"utf8")).toBe("proved");
   await writeFile(join(preview,"index.html"),"drift!");
   await expect(retainVisualProof(request)).rejects.toThrow("Preview changed");
   await expect(retainVisualProof({...request,files:[{...files[0]!,path:"a".repeat(256)}]})).rejects.toThrow("Path exceeds 256 characters");
   await expect(retainVisualProof({...request,files:[{...files[0]!,path:"index.html:alternate"}]})).rejects.toThrow("Safe unique preview path required");
   const {readdir}=await import("node:fs/promises");
   expect((await readdir(retained)).filter(name=>name.startsWith("proof-"))).toHaveLength(1);
 } finally {await rm(root,{recursive:true,force:true})}
});

test("browser stage uses exact dry-run publication bytes and verifies the same receipt before checkout",async()=>{
 const source=await Bun.file(join(import.meta.dir,"stage-verified-dwg.ts")).text();
 expect(source).toMatch(/target:\s*checkout/);
 expect(source).toMatch(/dryRun:\s*true[\s\S]*inspectPreview:\s*async\s*\(preview, verifiedPreview\)/);
 expect(source).toContain("serveStaticSite(preview)");
 expect(source).toMatch(/await checkPreview\(\);[\s\S]*verifiedPreview:\s*\{scope:\s*"publication",receipt:\s*verifiedPreview\}/);
 expect(source).toContain("files:verifiedPreview.files");
});
