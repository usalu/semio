import Ajv from "ajv";
import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import {existsSync,lstatSync,mkdirSync,mkdtempSync,renameSync,rmSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import {allocateNativeDirectoryV1,nativeDirectoryCaseModeV1,nativeDirectoryLayoutV1} from "../../🟦️.ts";
import {createNativeDirectoryJournaledPortV1} from "../../🪟️journal/🟦️.ts";
import schema from "../../🧬️schema/🔣️.json" with {type:"json"};
import {createNativeWindowsHostPortV1,type NativeWindowsBindingV1} from "../🟦️.ts";
import cases from "./case-readback.json" with {type:"json"};

test("Windows directory allocation publishes only after verified case mode on its original volume",()=>{
 const ajv=new Ajv({strict:false});
 expect(ajv.validate({$schema:schema.$schema,definitions:schema.definitions,$ref:"#/definitions/WindowsCaseReadbackFixture"},cases)).toBe(true);
 using db=new Database(":memory:");
 const judge=db.query<{outcome:string},[string]>(`WITH input(value) AS (VALUES(json(?)))
 SELECT CASE WHEN NOT json_extract(value,'$.inherited') AND json_extract(value,'$.setStatus') = 3221225659 AND NOT json_extract(value,'$.replaced') THEN 'fold-safe'
 WHEN json_extract(value,'$.queryStatus') = 0 AND json_extract(value,'$.returnedBytes') = 4 AND json_extract(value,'$.flags') = 1 AND json_extract(value,'$.closeOk') AND NOT json_extract(value,'$.replaced') AND (json_extract(value,'$.inherited') OR json_extract(value,'$.setStatus') = 0) THEN 'sensitive'
 ELSE 'refused' END AS outcome FROM input`);
 const directory=mkdtempSync(join(tmpdir(),"case-readback-"));
 try{
  for(const row of cases){
   const layout=nativeDirectoryLayoutV1(join(directory,row.id));
   mkdirSync(layout.directory);mkdirSync(layout.root);
   const synthetic="C:\\cache\\volume",backup=layout.volume+".original";
   const calls:string[]=[];let volumeInode:bigint|undefined,probes=0;
   const binding:NativeWindowsBindingV1={
    createFile:(path,access,share,disposition,flags)=>{
     calls.push("open");expect(path.toString("utf16le")).toBe("\\\\?\\C:\\cache\\volume\0");expect(access).toBe(row.inherited?0x80:0x180);
     expect([share,disposition,flags]).toEqual([7,3,0x02200000]);expect(existsSync(layout.anchor)).toBe(false);volumeInode=lstatSync(layout.volume,{bigint:true}).ino;return 5n;
    },
    setCaseInformation:(handle,status,information,bytes,informationClass)=>{
     calls.push("set");expect([handle,status.length,information.readUInt32LE(),bytes,informationClass]).toEqual([5n,16,1,4,71]);return row.setStatus|0;
    },
    queryCaseInformation:(handle,status,information,bytes,informationClass)=>{
     calls.push("query");expect([handle,status.length,bytes,informationClass]).toEqual([5n,16,4,71]);
     expect(lstatSync(layout.volume,{bigint:true}).ino).toBe(volumeInode);expect(existsSync(layout.anchor)).toBe(false);
     status.writeBigUInt64LE(BigInt(row.returnedBytes),8);information.writeUInt32LE(row.flags);return row.queryStatus|0;
    },
    closeHandle:handle=>{calls.push("close");expect(handle).toBe(5n);return row.closeOk?1:0;},
    moveFileEx:()=>0,flushFileBuffers:()=>1,getDiskFreeSpaceEx:()=>0,lastError:()=>6,close:()=>{},
   };
   const host=createNativeWindowsHostPortV1(binding);
   const windows=createNativeDirectoryJournaledPortV1(host);
   const port={...windows,flush:()=>{},
    prepareVolume:(path:string,inherited?:boolean)=>{
     expect(path).toBe(layout.volume);windows.prepareVolume(synthetic,inherited);
     if(row.replaced){renameSync(layout.volume,backup);mkdirSync(layout.volume);}
    },
   };
   const run=()=>allocateNativeDirectoryV1({directory:layout.directory,filesystemBytes:33554432,maximumPhysicalBytes:34603008},()=>{
    probes++;return row.inherited||probes===2;
   },port);
   expect(judge.get(JSON.stringify(row))?.outcome,row.id).toBe(row.outcome);
   if(row.outcome==="refused"){
    expect(run,row.id).toThrow();expect(existsSync(layout.anchor),row.id).toBe(false);
    expect(existsSync(layout.volume),row.id).toBe(row.replaced);
   }else{
    run();expect(nativeDirectoryCaseModeV1(layout.directory),row.id).toBe(row.outcome);
   }
   expect(calls,row.id).toEqual(["open",...row.inherited?[]:["set"],...row.inherited||row.setStatus===0?["query"]:[],"close"]);
   expect(probes,row.id).toBe(row.outcome==="sensitive"&&!row.inherited||row.replaced?2:1);
  }
 }finally{rmSync(directory,{recursive:true,force:true});}
});
