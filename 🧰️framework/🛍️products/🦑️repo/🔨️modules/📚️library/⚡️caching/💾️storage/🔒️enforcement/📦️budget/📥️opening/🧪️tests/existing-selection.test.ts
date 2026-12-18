import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {linkSync,mkdtempSync,mkdirSync,readFileSync,rmSync,symlinkSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {nativeStorageBackendOfDirectoryV1} from "../../../../../../../../../../🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/📋️contract/🟦️.ts";
import rows from "./existing-selection.json" with {type:"json"};

test("physical partition anchors select their current declared owner",()=>{
 const generated=join(process.cwd(),".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/SEMIO-MCP-WORKING-END-TO-END/🗑️generated");mkdirSync(generated,{recursive:true});const area=mkdtempSync(join(generated,"partition-selection-")),db=new Database(":memory:");
 try{for(const row of rows){const directory=join(area,row.id);mkdirSync(directory);let unsupported=false;for(const file of row.files)if(file.startsWith("link:")){try{symlinkSync("missing",join(directory,file.slice(5)));}catch(error){if(process.platform!=="win32"||!["EPERM","EACCES"].includes((error as NodeJS.ErrnoException).code??""))throw error;unsupported=true;}}else if(file.startsWith("hard:")){const source=join(directory,"other");writeFileSync(source,"owned");linkSync(source,join(directory,file.slice(5)));}else writeFileSync(join(directory,file),"owned");if(unsupported)continue;
  const invalid=Number(row.files.some(file=>file.startsWith("link:")||file.startsWith("hard:"))),mounted=Number(row.files.includes("fixed.dmg")),dir=Number(row.files.includes("fixed.dir")),oracle=db.query<{result:string},[number,number,number,string,number]>("select case when ?1 then 'refused' when ?2 and ?3 then ?4 when ?2 and ?4='directory-partition' and not ?5 then 'refused' when ?2 then 'mounted-image' else ?4 end result").get(invalid,mounted,dir,row.backend,Number(row.reuse))!;
  let actual:string;try{actual=nativeStorageBackendOfDirectoryV1(directory,{platform:"darwin",backend:row.backend,require:[]},row.reuse).id;}catch{actual="refused";}expect(actual,row.id).toBe(row.result);expect(oracle.result,row.id).toBe(row.result);
 }}finally{db.close();rmSync(area,{recursive:true,force:true});}
});

test("partition opener retains leases before dispatching to the current platform owner",()=>{
 const source=readFileSync(new URL("../🟦️.ts",import.meta.url),"utf8"),start=source.indexOf("export async function openRepositoryCachePartitionAttemptV1"),body=source.slice(start,source.indexOf("export function",start)),lease=body.indexOf("await leases.recheck()");
 expect(lease).toBeGreaterThan(-1);expect(body.indexOf("openExistingNativePlatformImageV1(options,\"mounted\")")).toBeGreaterThan(lease);expect(body.indexOf("openNativePlatformStorageV1(options)")).toBeGreaterThan(lease);
});
