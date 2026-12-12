import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {createNativeImageSharedReaderV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🤲️shared-read/🟦️.ts";
import {mountedUploaderDescriptorV1,withMountedUploaderV1} from "./uploader-mounted-owner.ts";
import rows from "./uploader-mounted-owner.json" with {type:"json"};
import schema from "./uploader-mounted-owner.schema.json" with {type:"json"};

test("nested real reader refuses every missing or changed mounted custody",async()=>{
 using db=new Database(":memory:");const oracle=db.query("select ?='none' as allowed"),valid=new Ajv({strict:true}).compile(schema);
 const descriptor=mountedUploaderDescriptorV1({controlDirectory:"/c",leaseDirectory:"/l/m/data",leasesDirectory:"/l",rustDirectory:"/r",unitRoot:"/r/m/u"});
 for(const row of rows){
  expect(valid(row),row.fault).toBe(true);
  let entered=0,held=0,acquired=0,released=0,leases=0,inventoryCalls=0,leaseStats=0;
  const image=(path:string)=>path.startsWith("/l")?"l":"r";
  const stat=(path:string)=>{
   if(row.fault==="lease-missing"&&path==="/l/m/data")throw Error("missing");
   const owner=image(path),isRoot=path==="/l/m"||path==="/r/m"||path==="/l/m/data"||path==="/r/m/u",isBacking=path.endsWith("fixed.dmg"),dev=isRoot?((owner==="l"&&row.fault==="lease-unmounted")||(owner==="r"&&row.fault==="rust-unmounted")?1:owner==="l"?2:3):1;
   if(path==="/l/m/data")leaseStats++;
   return{dev,ino:isBacking?(row.fault==="backing-changed"&&inventoryCalls>0?99:10):path==="/l/m/data"&&row.fault==="lease-changed"&&leaseStats>2?21:20,size:isBacking?100:0,nlink:1,isDirectory:()=>!isBacking,isFile:()=>isBacking,isSymbolicLink:()=>false};
  };
  const port={stat,receipt:()=>({dev:1,ino:10,size:100}),ancestry:()=>{},inventory:async()=>{inventoryCalls++;return[{image:"/l/fixed.dmg",mounts:["/l/m"]},...(row.fault==="rust-inventory-missing"?[]:[{image:"/r/fixed.dmg",mounts:["/r/m"]}]),...(row.fault==="rust-inventory-duplicate"?[{image:"/else",mounts:["/r/m"]}]:[])];},
   acquire:async()=>{if(row.fault==="lease-busy")throw Error("busy");leases++;held++;acquired++;return{release(){held--;released++;}};},reader:createNativeImageSharedReaderV1};
  let passed=false;try{await withMountedUploaderV1(descriptor,new AbortController().signal,200,port,async()=>{entered++;return 1;});passed=true;}catch{}
  expect(passed,row.fault).toBe(row.allowed);expect(Boolean((oracle.get(row.fault) as {allowed:number}).allowed)).toBe(row.allowed);
  expect(entered,row.fault).toBe(row.allowed?1:0);expect(held,row.fault).toBe(0);expect(released,row.fault).toBe(acquired);
 }
});
