import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv from "ajv";
import {requireDarwinFundedCompilerLayoutV1,requireFundedDarwinCompilerGeometryV1} from "../🟦️.ts";
import geometry from "./geometry.json" with {type:"json"};
import schema from "../🧬️schema.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};

test("compiler path belongs to the exact funded native sibling mount",()=>{
 const validate=new Ajv({strict:true}).compile(schema),db=new Database(":memory:"),oracle=db.query("select substr(?1,-2)='/m' and ?2=substr(?1,1,length(?1)-2)||'-'||replace(hex(zeroblob(20)),'0','a') and ?3=?2||'/m/r' accepted");
 try{for(const row of cases){const input={version:1,parentRoot:row.parent,childDirectory:row.child,compilerDirectory:row.compiler};expect(validate(input),row.id).toBe(true);let accepted=true;try{requireDarwinFundedCompilerLayoutV1(input);}catch{accepted=false;}expect(accepted,row.id).toBe(row.accepted);expect(accepted,row.id).toBe(Boolean((oracle.get(row.parent,row.child,row.compiler)as{accepted:number}).accepted));}}finally{db.close();}
});

test("funded compiler geometry reserves APFS metadata and journal bytes before counting payload",()=>{
 const db=new Database(":memory:");
 const oracle=db.query(`with volume as (
  select case when ?1<=67108864 then ?1-40960 else ?1 end bytes
 ), payload as (
  select bytes-1048576-case when bytes>2147483648 then 1048576 else 0 end
    -(bytes+255)/256-1048576-524288 usable from volume
 )
 select (?2-?1=?3 and ?2<=?4 and usable>=?5) accepted from payload`);
 try{
  const {unitBytes:unit,workspaceBytes,artifactBytes,maximumBytes}=geometry;
  const budget={declaredCapacityBytes:maximumBytes,maximumWorkspaceBytes:workspaceBytes,maximumArtifactBytes:artifactBytes};
  for(const row of geometry.cases){
   const filesystemBytes=row.filesystemMiB*unit,maximumPhysicalBytes=row.physicalMiB*unit;
   const expected=oracle.get(filesystemBytes,maximumPhysicalBytes,unit,maximumBytes,workspaceBytes+artifactBytes) as {accepted:number};
   expect(Boolean(expected.accepted),row.id).toBe(row.accepted);
   const verify=()=>requireFundedDarwinCompilerGeometryV1({filesystemBytes,maximumPhysicalBytes},budget,unit);
   if(row.accepted)expect(verify,row.id).not.toThrow();
   else expect(verify,row.id).toThrow("Exact dedicated funded compiler geometry required");
  }
 }finally{db.close();}
});

test("the quote of the funded lane is host-independent: the declared capacity bounds it, however small the host fitted the original partition",async()=>{
 const {repositoryStrictStorageV1}=await import("../../../../🟦️.ts"),{repositoryFundedDarwinCompilerPlacementV1}=await import("../⚓️active.ts"),{privateRepositoryWorkspaceV1}=await import("../../../../../../../🧪️testing/🧫️private-repository/🟦️.ts"),repository=await privateRepositoryWorkspaceV1(),workspace=repository.root;
 const strict=repositoryStrictStorageV1(workspace),placement=repositoryFundedDarwinCompilerPlacementV1(workspace);
 expect(placement.child.maximumPhysicalBytes).toBeLessThanOrEqual(strict.declaredCapacityBytes);
 expect(()=>requireFundedDarwinCompilerGeometryV1(placement.child,{...strict,capacityBytes:placement.child.maximumPhysicalBytes/2},1048576)).not.toThrow();
});
