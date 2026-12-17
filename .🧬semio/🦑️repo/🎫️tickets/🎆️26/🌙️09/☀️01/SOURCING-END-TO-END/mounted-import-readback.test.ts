import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {isDeepStrictEqual} from "node:util";
import ts from "typescript";
import rows from "./mounted-import-readback.json" with {type:"json"};

test("ordinary mounted image open rechecks the exact committed store and parked record",async()=>{
 const filename="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/📥️adoption/📒️verify/🟦️.ts";
 const tree=ts.createSourceFile("verify.ts",readFileSync(filename,"utf8"),ts.ScriptTarget.Latest,true);
 const actual=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==="requireCommittedMountedImportV1");
 if(!actual)throw Error("Actual committed image reader required");
 const script=ts.transpileModule(actual.getText(tree).replace(/^export /u,""),{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 const db=new Database(":memory:");
 const canonical="/scratch/cache/r",parked="/scratch/cache/retained",terminalPath="/scratch/cache/terminal.json",control={};
 const hash=(value:Buffer|string)=>createHash("sha256").update(value).digest("hex");
 const newImage={backingIno:"40",receiptSha256:"received"};
 const placeholder={ino:"31"},old={canonical,receiptSha256:"old-receipt",backingIno:"12",placeholder:{parked,...placeholder}};
 const terminal={canonical,oldRecordSha256:hash(JSON.stringify(old)),parked,oldReceiptSha256:old.receiptSha256,newImage};
 try{
  const oracle=db.query("SELECT ?1 IN ('none','absent') AS accepted, ?1 IN ('none','backing','terminal-race') AS reads");
  for(const row of rows){
   let reads=0,terminalReads=0;
   const ports={dirname,join,isDeepStrictEqual,hash,createHash,validateJsonSchemaSubset:()=>[],oldSchema:{definitions:{Journal:{}}},
    mountedImportTerminalPathV1:()=>terminalPath,
    lstatSync:()=>row.fault==="absent"?undefined:{},
    readMountedImportTerminalV1:(value:unknown)=>value,
    readNativeImageRetirementFileV1:(path:string)=>{
     const value=path===terminalPath?{...terminal,canonical:row.fault==="canonical"?"/wrong":canonical}:
      {...old,receiptSha256:row.fault==="old-record"?"alternate":old.receiptSha256};
     const stamp=path===terminalPath&&row.fault==="terminal-race"?String(++terminalReads):"original";
     return {bytes:Buffer.from(JSON.stringify(value)),stamp};
    },
    observeEmptyDirectoryPlaceholderV1:()=>row.fault==="parked"?{ino:"32"}:placeholder,
    observeMountedRepublicationV1:async(owner:string,other:string,actualControl:unknown)=>{
     expect([owner,other,actualControl]).toEqual([canonical,canonical,control]);reads++;
     return row.fault==="backing"?{...newImage,backingIno:"41"}:newImage;
    },
   };
   const verify=Function(...Object.keys(ports),script+"return requireCommittedMountedImportV1;")(...Object.values(ports)) as (directory:string,control:unknown)=>Promise<void>;
   let accepted=true;
   try{await verify(canonical,control);}catch{accepted=false;}
   expect({accepted:Number(accepted),reads},row.fault).toEqual(oracle.get(row.fault));
   expect([accepted,reads],row.fault).toEqual([row.accepted,row.reads]);
  }
 }finally{db.close();}
});
