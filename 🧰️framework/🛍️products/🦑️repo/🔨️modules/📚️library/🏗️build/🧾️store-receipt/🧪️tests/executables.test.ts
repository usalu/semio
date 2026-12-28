import {test,expect} from "bun:test";
import Ajv from "ajv";
import {chmodSync,mkdirSync,mkdtempSync,readFileSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import schema from "../🧬️schema/🔣️.json" with {type:"json"};
import cases from "./executables.cases.json" with {type:"json"};
import {encodeStoreReceiptV1,parseStoreReceiptV1,recordStoreContentV1,requireStoreReceiptV1,verifyStoreReceiptV1} from "../🟨️.mjs";

const entry=(row:typeof cases[number])=>({path:row.entry,kind:row.kind,bytes:1,files:1,sha256:"a".repeat(64),executables:row.executables});
const receipt=(e:unknown)=>({version:1,project:"p",target:"build",entries:[e],links:[]});
const schemaEntry=new Ajv({strict:false}).compile({$ref:"#/definitions/Entry",definitions:schema.definitions});

test("neutral executable path constraints",()=>{
 for(const row of cases){const e=entry(row),valid=(()=>{try{requireStoreReceiptV1(receipt(e));return true;}catch{return false;}})();expect(valid,row.name).toBe(row.valid);if(row.valid)expect(schemaEntry(e),row.name).toBe(true);}
 const rust={...entry(cases[1]!),path:"published/0123456789abcdef0123/release",store:"rust"};expect(schemaEntry(rust)).toBe(false);expect(()=>requireStoreReceiptV1(receipt(rust))).toThrow();
});

test("writer attests owned executable and verification rejects mode changes",async()=>{
 const root=mkdtempSync(join(tmpdir(),"receipt-exec-")),dir=join(root,"store"),file=join(dir,"tool"),out=join(root,"receipt.json");
 try{mkdirSync(dir);writeFileSync(file,"binary");if(process.platform!=="win32")chmodSync(file,0o755);
 const environment={SEMIO_TASK_RECEIPT:out,SEMIO_TASK_PROJECT:"p",SEMIO_TASK_TARGET:"build"};
 await recordStoreContentV1({workspaceRoot:root,environment,paths:[dir],executablePaths:[file]});
 const result=parseStoreReceiptV1(readFileSync(out,"utf8"));expect(result.entries[0]!.executables).toEqual(["store/tool"]);expect(parseStoreReceiptV1(encodeStoreReceiptV1(result))).toEqual(result);expect((await verifyStoreReceiptV1(root,result)).state).toBe("valid");
 if(process.platform!=="win32"){chmodSync(file,0o644);expect((await verifyStoreReceiptV1(root,result)).state).toBe("invalid");await expect(recordStoreContentV1({workspaceRoot:root,environment,paths:[dir],executablePaths:[file]})).rejects.toThrow();}
 if(process.platform!=="win32")chmodSync(file,0o755);
 await expect(recordStoreContentV1({workspaceRoot:root,environment,paths:[],executablePaths:[file]})).rejects.toThrow();
 await expect(recordStoreContentV1({workspaceRoot:root,environment,paths:[dir,file],executablePaths:[file]})).rejects.toThrow();
 await expect(recordStoreContentV1({workspaceRoot:root,environment,paths:[dir],executablePaths:["store/tool"]})).rejects.toThrow();
 await expect(recordStoreContentV1({workspaceRoot:root,environment,paths:[dir],executablePaths:[file,file]})).rejects.toThrow();
 }finally{rmSync(root,{recursive:true,force:true});}
});
