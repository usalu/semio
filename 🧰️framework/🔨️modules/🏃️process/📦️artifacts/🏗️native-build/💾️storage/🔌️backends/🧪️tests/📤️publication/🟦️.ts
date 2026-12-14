import {expect,test} from "bun:test";
import {mkdtempSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";
import "../../🧩️builtin/🟦️.ts";
import {nativeStorageBackendsV1,nativeStorageOperationsV1,nativeStoragePublicationEnvelopeV1,nativeStoragePublicationReceiptViolationsV1,nativeStoragePublicationV1} from "../../📋️contract/🟦️.ts";
import fixture from "./🧫️fixtures/🔣️.json";

const python=():string=>{const found=Bun.which("python3")??Bun.which("python");if(!found)throw Error("Independent Python oracle required");return found;};
const ask=(program:string,...args:string[]):unknown=>{const run=Bun.spawnSync([python(),"-I","-c",program,...args],{stdout:"pipe",stderr:"pipe"});if(run.exitCode!==0)throw Error(run.stderr.toString());return JSON.parse(run.stdout.toString());};
const directoryOf=(backend:string):{directory:string;done():void}=>{
 const directory=mkdtempSync(join(tmpdir(),"publication-"));
 writeFileSync(join(directory,nativeStorageBackendsV1.find(row=>row.id===backend)!.backingFilename),"x");
 return {directory,done:()=>rmSync(directory,{recursive:true,force:true})};
};
const withHost=(receipt:Record<string,unknown>):Record<string,unknown>=>receipt.platform==="HOST"?{...receipt,platform:process.platform}:receipt.platform==="OTHER"?{...receipt,platform:process.platform==="linux"?"win32":"linux"}:receipt;

test("every declared backend binds the same closed list of publication operations and only the directory partition keeps a durable envelope",()=>{
 const keys=["commandAdmitted","envelope","freshUsedBytes","fundingEnvelopeBytes","information","namespace","receiptViolations","retireInitialMetadata","runtimeEntry","withCommandAdmission"];
 for(const row of nativeStorageBackendsV1)expect(Object.keys(nativeStorageOperationsV1(row.id).publication).sort(),row.id).toEqual(keys);
 expect(nativeStorageOperationsV1("mounted-image").publication.envelope).toBeUndefined();
 expect(nativeStoragePublicationEnvelopeV1()).toBe(nativeStorageOperationsV1("directory-partition").publication.envelope!);
 expect(nativeStorageOperationsV1("directory-partition").publication.namespace()).toEqual({receipt:"image.json",root:"m",volume:"v"});
 expect(nativeStorageOperationsV1("mounted-image").publication.namespace()).toEqual({receipt:"image.json",root:"m",volume:undefined});
 expect(nativeStorageOperationsV1("mounted-image").publication.commandAdmitted("/usr/bin/hdiutil",["attach"])).toBe(false);
 expect(nativeStorageOperationsV1("directory-partition").publication.commandAdmitted("/usr/bin/hdiutil",["attach","-x"])).toBe(false);
});

test("a receipt is judged by the neutral core and the receipt of the backend that owns its directory, equal to the independent Python reading of the core",()=>{
 const program="import json,sys\ncore=json.loads(sys.argv[1]);out=[]\nfor row in json.loads(sys.argv[2]):\n r=row['receipt']\n out.append(all(k in r for k in core))\nprint(json.dumps(out))";
 const independent=ask(program,JSON.stringify(fixture.core),JSON.stringify(fixture.receipts)) as boolean[];
 fixture.receipts.forEach((row,index)=>{
  const {directory,done}=directoryOf(row.backend);
  try{
   const violations=nativeStoragePublicationReceiptViolationsV1(directory,withHost(row.receipt as Record<string,unknown>),{host:row.host});
   expect(violations.length===0,row.name).toBe(row.valid);
   if(!independent[index])expect(violations.length,row.name).toBeGreaterThan(0);
   expect(nativeStoragePublicationV1(directory)).toBe(nativeStorageOperationsV1(row.backend).publication);
  }finally{done();}
 });
});
