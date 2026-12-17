import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./activation-cut-selection-cases.json" with {type:"json"};
import {prepareConnectedPdfSelectionV1} from "./activation-cut-selection.ts";

const cut="a".repeat(64),other="b".repeat(64),products="/products",modulePath=`/products/c/${cut}/browser/prototype/modules/📘️stdio-pdf`,source="/cut",group={sourceCutDigest:cut},files={"core.wasm":"c".repeat(64)};
const product={module:modulePath,cut,mode:"prototype" as const,receipt:{},fingerprint:files,group};
const proof=JSON.stringify({cut,files,group});
test("connected activation accepts only a paired physical cut and matching grouped proof",async()=>{
 const sql=new Database(":memory:");
 try{for(const row of cases){const requested=row.module==="cut"?modulePath:row.module==="foreign"?modulePath.replace(cut,other):row.module==="noncanonical"?modulePath+"/..":undefined;const environment={PDF_CONNECTED_COMPONENT_MODULE:requested,PDF_CONNECTED_SOURCE_ROOT:row.source?source:undefined,PDF_CONNECTED_COMPONENT_PROOF:row.proof?"/proof":undefined};
 const oracle=Boolean((sql.query("select (?1 is null and ?2 is null) or (?1='cut' and ?2='source' and ?3='proof') accepted").get(row.module,row.source,row.proof) as {accepted:number}).accepted);expect(oracle,row.name).toBe(row.accepted);
 const prepare=()=>prepareConnectedPdfSelectionV1(products,environment,"📘️stdio-pdf","/repo",{read:async()=>Buffer.from(proof),verify:async()=>product as never});
 if(row.accepted){const selected=await prepare();expect(selected.module).toBe(row.module?modulePath:"/products/browser/prototype/modules/📘️stdio-pdf");expect(selected.cut).toBe(row.module?cut:undefined);}else await expect(prepare()).rejects.toThrow();
 }}finally{sql.close();}
});

test("cut selection refuses changed proof, product, or source identity at recheck",async()=>{
 let currentProof=proof,currentProduct=structuredClone(product);const io={read:async()=>Buffer.from(currentProof),verify:async()=>currentProduct as never};const env={PDF_CONNECTED_COMPONENT_MODULE:modulePath,PDF_CONNECTED_SOURCE_ROOT:source,PDF_CONNECTED_COMPONENT_PROOF:"/proof"};
 const selected=await prepareConnectedPdfSelectionV1(products,env,"📘️stdio-pdf","/repo",io);await selected.recheck();
 currentProof=proof+" ";await expect(selected.recheck()).rejects.toThrow();currentProof=proof;
 currentProduct={...currentProduct,fingerprint:{"core.wasm":"d".repeat(64)}};await expect(selected.recheck()).rejects.toThrow();
 currentProduct=structuredClone(product);currentProduct.cut=other;await expect(selected.recheck()).rejects.toThrow();
});

test("the initial verifier must bind the exact cut, source and grouped product",async()=>{
 const env={PDF_CONNECTED_COMPONENT_MODULE:modulePath,PDF_CONNECTED_SOURCE_ROOT:source,PDF_CONNECTED_COMPONENT_PROOF:"/proof"};
 const bad=[{...product,group:undefined},{...product,cut:other},{...product,module:modulePath.replace(cut,other)},{...product,fingerprint:{"core.wasm":"d".repeat(64)}}];
 for(const row of bad)await expect(prepareConnectedPdfSelectionV1(products,env,"📘️stdio-pdf","/repo",{read:async()=>Buffer.from(proof),verify:async()=>row as never})).rejects.toThrow();
 await expect(prepareConnectedPdfSelectionV1(products,env,"📘️stdio-pdf","/repo",{read:async()=>Buffer.from(proof),verify:async(p,m,s,r)=>{expect([p,m,s,r]).toEqual([products,modulePath,source,"/repo"]);throw Error("physical source mismatch");}})).rejects.toThrow("physical source mismatch");
});
