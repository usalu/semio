import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {mkdir,mkdtemp,rm,writeFile,symlink,cp} from "node:fs/promises";
import {join} from "node:path";
import cases from "./activation-vendor-cases.json" with {type:"json"};
import {assertConnectedVendorUnchangedV1,inspectConnectedVendorV1,selectConnectedVendorV1,verifyConnectedVendorV1} from "./activation-vendor.ts";

test("vendor selection follows the verified module cut and keeps the shared default",()=>{
 const sql=new Database(":memory:");try{for(const row of cases){const expected=(sql.query("select case when ?1 is null then 'shared' when length(?1)=64 and ?1 not glob '*[^0-9a-f]*' then 'cut' else 'reject' end value").get(row.cut) as {value:string}).value;expect(expected).toBe(row.expected);const run=()=>selectConnectedVendorV1("/products",row.cut??undefined,"🪞️vendor/preview2");if(expected==="reject")expect(run).toThrow();else expect(run()).toBe(expected==="cut"?`/products/c/${row.cut}/browser/prototype/modules/🪞️vendor/preview2`:"/products/browser/prototype/modules/🪞️vendor/preview2");}}finally{sql.close();}
});

test("managed cut vendor refuses absent, foreign, modified, symlinked and changed copies",async()=>{
 const dir=await mkdtemp(join(import.meta.dir,"🗑️generated/v-")),products=dir,vendor=join(dir,"v"),copy=join(dir,"w");
 try{await expect(verifyConnectedVendorV1(products,vendor)).rejects.toThrow();await mkdir(vendor,{recursive:true});await writeFile(join(vendor,"shim.js"),"export {};\n");const manifest=join(vendor,".semio-artifact.json");await writeFile(manifest,JSON.stringify({version:1,owner:"foreign",files:["shim.js"]}));await expect(verifyConnectedVendorV1(products,vendor)).rejects.toThrow();
 await writeFile(manifest,"not json");await expect(verifyConnectedVendorV1(products,vendor)).rejects.toThrow();
 await writeFile(manifest,JSON.stringify({version:1,owner:"browser-support:preview2",files:[]}));await expect(verifyConnectedVendorV1(products,vendor)).rejects.toThrow();
 await writeFile(manifest,JSON.stringify({version:1,owner:"browser-support:preview2",files:["shim.js"]}));const baseline=await verifyConnectedVendorV1(products,vendor);await cp(vendor,copy,{recursive:true});expect(await inspectConnectedVendorV1(copy)).toEqual(baseline);
 await assertConnectedVendorUnchangedV1(products,vendor,copy,baseline);await writeFile(join(copy,"shim.js"),"changed");expect(await inspectConnectedVendorV1(copy)).not.toEqual(baseline);await expect(assertConnectedVendorUnchangedV1(products,vendor,copy,baseline)).rejects.toThrow();await writeFile(join(copy,"shim.js"),"export {};\n");await writeFile(join(vendor,"shim.js"),"changed");expect(await verifyConnectedVendorV1(products,vendor)).not.toEqual(baseline);await expect(assertConnectedVendorUnchangedV1(products,vendor,copy,baseline)).rejects.toThrow();await symlink("shim.js",join(vendor,"alias"));await expect(verifyConnectedVendorV1(products,vendor)).rejects.toThrow();
 }finally{await rm(dir,{recursive:true,force:true});}
});
