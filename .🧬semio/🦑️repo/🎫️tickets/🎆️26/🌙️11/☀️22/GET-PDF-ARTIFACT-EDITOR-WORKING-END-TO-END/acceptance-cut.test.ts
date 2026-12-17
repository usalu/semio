import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {mkdir,mkdtemp,rm,writeFile} from "node:fs/promises";
import {join} from "node:path";
import {tmpdir} from "node:os";
import snapshotSchema from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🧬️schema/🔣️.json" with {type:"json"};
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import schema from "./acceptance-cut-cases.schema.json" with {type:"json"};
import cases from "./acceptance-cut-cases.json" with {type:"json"};
import retainedCases from "./retained-pdf-bridge-cases.json" with {type:"json"};
import {cutEvidenceMatches,managedPdfProofMatchesV1,requirePdfSourceCutV1,retainedPdfBridgeMatchesV1,verifyManagedPdfProductV1} from "./acceptance-cut.ts";
import groupFixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🏗️build/🧩️driver-stages/📸️plan/🏁️completion/🧩️members/🧪️tests/🔣️.json" with {type:"json"};
test("cut acceptance requires exact cut, managed bytes, proof and instance",()=>{
 expect(new Ajv({strict:true}).compile(schema)(cases)).toBe(true);const db=new Database(":memory:"),query=db.query("SELECT ?1 = ?2 AND ?3 AND ?4 AND ?5 AS accepted");
 try{for(const row of cases){const oracle=query.get(row.cut,row.receiptCut,Number(row.proof),Number(row.product),Number(row.instance)) as {accepted:number};expect(Boolean(oracle.accepted),row.name).toBe(row.accepted);expect(cutEvidenceMatches(row),row.name).toBe(row.accepted);}}finally{db.close();}
});

test("grouped staged proof requires the exact verified group and every product fingerprint",()=>{
 const group=groupFixture.publication,files={"module.js":"a"},actual={group,fingerprint:files},db=new Database(":memory:");
 try{for(const [proof,expected] of [[{group,files},true],[{group:{...group,sourceCutDigest:"0".repeat(64)},files},false],[{group,files:{"module.js":"b"}},false],[{files},false]] as const){const oracle=db.query("select json(?1)=json(?2) and json(?3)=json(?4) ok").get(JSON.stringify(proof.group??null),JSON.stringify(group),JSON.stringify(proof.files),JSON.stringify(files)) as {ok:number};expect(Boolean(oracle.ok)).toBe(expected);expect(managedPdfProofMatchesV1(proof,actual as never)).toBe(expected);}}finally{db.close();}
});

test("pre-serve verifier refuses paths outside the exact managed cut",async()=>{
 await expect(verifyManagedPdfProductV1(process.cwd(),"/unmanaged",undefined,process.cwd())).rejects.toThrow();
});


test("PDF cut binds the explicit checkout origin, not the package cwd",async()=>{
 const base=await mkdtemp(join(import.meta.dir,"🗑️generated/pdf-cut-origin-")),origin=join(base,"checkout"),packageDir=join(origin,"package"),rows=Buffer.from("fixture rows\n"),digest=createHash("sha256").update(rows).digest("hex"),protocol=snapshotSchema.definitions.Protocol.const,cut=join(base,digest.slice(0,protocol.idCharacters)),db=new Database(":memory:");
 try{await mkdir(packageDir,{recursive:true});await mkdir(cut);await writeFile(join(cut,protocol.rowsName),rows);await writeFile(join(cut,protocol.receiptName),JSON.stringify({origin,digest,files:1,bytes:rows.length}));for(const candidate of [origin,packageDir,join(base,"foreign")]){const expected=Boolean((db.query("select ?1 = ?2 as ok").get(candidate,origin) as {ok:number}).ok);let accepted=true;try{await requirePdfSourceCutV1(cut,candidate,digest);}catch{accepted=false;}expect(accepted).toBe(expected);}await expect(requirePdfSourceCutV1(cut,origin,"0".repeat(64))).rejects.toThrow();}finally{db.close();await rm(base,{recursive:true,force:true});}
});

test("retained bridge requires the anchored activation, proof, cut and exact bytes",()=>{
 const sha=(s:string)=>createHash("sha256").update(s).digest("hex"),bridge=sha("bridge"),proof=JSON.stringify({files:{"🌉️bridge.js":bridge},group:{sourceCutDigest:"cut"}}),evidence=JSON.stringify({pdfEvidence:{kind:"managed-pdf",module:"/repo/product",sourceRoot:"/cut",cut:"cut",sha256:sha(proof)}}),anchor=sha(evidence),db=new Database(":memory:");
 try{expect(new Ajv({strict:true}).validate({type:"array",items:{type:"object",required:["name","accepted"],additionalProperties:false,properties:{name:{enum:["exact","evidence","proof","bridge","cut","module","source","group"]},accepted:{type:"boolean"}}}},retainedCases)).toBe(true);for(const row of retainedCases){const changed=(name:string)=>row.name===name,oracle=Boolean((db.query("select ?1 = 'exact' as ok").get(row.name) as {ok:number}).ok);expect(oracle).toBe(row.accepted);expect(retainedPdfBridgeMatchesV1(Buffer.from(evidence+(changed("evidence")?" ":"")),Buffer.from(proof+(changed("proof")?" ":"")),anchor,{cut:changed("cut")?"wrong":"cut",module:changed("module")?"/other":"/repo/product",sourceRoot:changed("source")?"/other":"/cut",bridgeSha256:changed("bridge")?sha("other"):bridge,group:{sourceCutDigest:changed("group")?"wrong":"cut"}})).toBe(oracle);}}finally{db.close();}
});

 test("declared machine state confines exact cut products", async()=>{
 const { acceptanceProductsRootV1 } = await import("./acceptance-cut.ts");
 const { selectPdfModule } = await import("./activation-module.ts");
 const before=process.env.SEMIO_MACHINE_STATE_DIRECTORY; const state=join(tmpdir(),"semio-pdf-state-test");
 try { process.env.SEMIO_MACHINE_STATE_DIRECTORY=state; const root=acceptanceProductsRootV1("/workspace"); expect(root).toBe(join(state,"b/p/m")); const exact=join(root,"c","a".repeat(64),"browser/prototype/modules/📘️stdio-pdf"); const db=new Database(":memory:"); try { expect(Boolean((db.query("select ?1 = ?2 as ok").get(selectPdfModule(root,exact,true,"📘️stdio-pdf"),exact) as {ok:number}).ok)).toBe(true); expect(()=>selectPdfModule(root,join("/elsewhere",exact.slice(1)),true,"📘️stdio-pdf")).toThrow(); } finally {db.close();} } finally { if(before===undefined) delete process.env.SEMIO_MACHINE_STATE_DIRECTORY; else process.env.SEMIO_MACHINE_STATE_DIRECTORY=before; }
 });
