import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {landOverlayVolumeNextV1,readLandOverlayVolumePolicyV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/💽️volume/🟦️.ts";
import {readRepositoryCacheBudgetV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import budget from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json" with {type:"json"};
import fixture from "./macos-compiler-placement-authority.json" with {type:"json"};

test("checkout readiness and compiler placement are distinct authority facts",()=>{
 const db=new Database(":memory:");
 try{
  const args=readLandOverlayVolumePolicyV1().create.arguments;
  expect(args[args.indexOf("-fs")+1]).toBe("APFS");
  const overlay=db.query("SELECT CASE WHEN ?1 <> 'darwin' THEN 'none' WHEN NOT ?2 THEN 'create' WHEN NOT ?3 THEN 'attach' WHEN ?4 THEN 'ready' ELSE 'mark' END AS step");
  for(const {id,platform,image,mounted,marked,expected} of fixture.overlay){
   expect(landOverlayVolumeNextV1(platform,{image,mounted,marked}),id).toBe(expected);
   expect(overlay.get(platform,Number(image),Number(mounted),Number(marked)),id).toEqual({step:expected});
  }
  const placement=db.query("SELECT (substr(?1,1,1) <> '/' AND instr('/'||?1||'/','/../') = 0) AS admitted");
  for(const {id,path,expected} of fixture.placement){
   const candidate={...budget,partitions:{...budget.partitions,rust:{...budget.partitions.rust,directory:path}}};
   let accepted=true;try{readRepositoryCacheBudgetV1(candidate);}catch{accepted=false;}
   expect(accepted,id).toBe(expected);
   expect(placement.get(path),id).toEqual({admitted:Number(expected)});
  }
 }finally{db.close();}
});
