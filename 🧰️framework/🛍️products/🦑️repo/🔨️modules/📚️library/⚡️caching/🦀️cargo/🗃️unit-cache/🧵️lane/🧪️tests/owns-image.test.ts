import{expect,test}from"bun:test";
import{Database}from"bun:sqlite";
import{mkdirSync,mkdtempSync,rmSync,lstatSync}from"node:fs";
import{tmpdir}from"node:os";
import{dirname,join}from"node:path";
import{laneOwnsImageV1,lanePathsV1}from"../🟦️.ts";

test("lane image ownership agrees with device identity and a missing lane is not owned",()=>{
 const root=mkdtempSync(join(tmpdir(),"lane-image-"));using db=new Database(":memory:");
 try{const base=lanePathsV1(root,"lane1").base;expect(laneOwnsImageV1(root,"lane1")).toBe(false);mkdirSync(base,{recursive:true});const oracle=db.query("SELECT ?1 <> ?2 AS owned").get(lstatSync(base).dev,lstatSync(dirname(base)).dev) as {owned:number};expect(laneOwnsImageV1(root,"lane1")).toBe(Boolean(oracle.owned));}
 finally{rmSync(root,{recursive:true,force:true});}
});

test("the idle lane collector imports its ownership contract",async()=>{
 const collector=await import("../../🧹️gc/🧵️lanes/🟦️.ts");expect(typeof collector.collectIdleLanesV1).toBe("function");
});
