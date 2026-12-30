import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdtempSync,mkdirSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import fixture from "./receipt.json" with {type:"json"};
import {recordPublishedWasmV1} from "../📤️publication/🟦️.ts";
import {parseStoreReceiptV1,verifyStoreReceiptV1} from "../../../../🏗️build/🧾️store-receipt/🟨️.mjs";

test("published Wasm receipt covers the complete artifact including its manifest",async()=>{
 const root=mkdtempSync(join(tmpdir(),"wasm-receipt-")),dir=join(root,"product"),receipt=join(root,"wasm.json");
 try{mkdirSync(dir);for(const row of fixture.files)writeFileSync(join(dir,row.path),row.text);const environment={SEMIO_TASK_RECEIPT:receipt,SEMIO_TASK_PROJECT:"nodegraph",SEMIO_TASK_TARGET:"wasm"};
 await recordPublishedWasmV1({workspaceRoot:root,originalRoot:root},root,dir,environment);const value=parseStoreReceiptV1(readFileSync(receipt,"utf8"));using db=new Database(":memory:");const count=(db.query("select count(*) as count from json_each(?1)").get(JSON.stringify(fixture.files)) as {count:number}).count;
 expect(value.entries[0]!.files).toBe(count);expect(count).toBe(fixture.expectedFiles);expect((await verifyStoreReceiptV1(root,value)).state).toBe("valid");
 writeFileSync(join(dir,".semio-artifact.json"),"changed");expect((await verifyStoreReceiptV1(root,value)).state).toBe("invalid");
 }finally{rmSync(root,{recursive:true,force:true});}
});
test("snapshot Wasm receipt observes the original machine workspace",async()=>{
 const base=mkdtempSync(join(tmpdir(),"wasm-snapshot-receipt-")),live=join(base,"live"),snapshot=join(base,"snapshot"),dir=join(live,fixture.snapshotReceiptPath),receipt=join(base,"receipt.json");
 try{mkdirSync(dir,{recursive:true});mkdirSync(snapshot);for(const row of fixture.files)writeFileSync(join(dir,row.path),row.text);const environment={SEMIO_TASK_RECEIPT:receipt,SEMIO_TASK_PROJECT:"nodegraph",SEMIO_TASK_TARGET:"wasm"};
 await recordPublishedWasmV1({workspaceRoot:snapshot,originalRoot:live},snapshot,dir,environment);const value=parseStoreReceiptV1(readFileSync(receipt,"utf8"));using db=new Database(":memory:");const oracle=db.query("select ?1 = ?2 as same").get(value.entries[0]!.path,fixture.snapshotReceiptPath) as {same:number};expect(oracle.same).toBe(1);expect((await verifyStoreReceiptV1(live,value)).state).toBe("valid");
 }finally{rmSync(base,{recursive:true,force:true});}
});
