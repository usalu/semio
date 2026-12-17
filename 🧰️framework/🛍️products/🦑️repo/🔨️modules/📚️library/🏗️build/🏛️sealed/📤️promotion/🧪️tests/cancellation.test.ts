import{test,expect}from"bun:test";
import{Database}from"bun:sqlite";
import{readdirSync,rmSync}from"node:fs";
import{sealedEntryOfV1,readSealedPointerV1}from"../../🟦️.ts";
import{resolveSealedImplementationV1}from"../🟦️.ts";
import{fixtureCaptureV1,fixtureEntryV1,fixtureLoaderV1,makeFixtureWorkspaceV1,testPolicyV1}from"../../🧪️tests/🧫️fixtures/🟦️.ts";
import fixture from"./cancellation.json"with{type:"json"};

test("cancellation after capture or before publication keeps the pointer and releases staged custody",async()=>{
 using db=new Database(":memory:");for(const row of fixture.cases){const root=makeFixtureWorkspaceV1(),entry=sealedEntryOfV1(root,fixtureEntryV1,testPolicyV1),stop=new AbortController();let didCapture=false;
  try{const action=resolveSealedImplementationV1(root,entry,{policy:testPolicyV1,loader:fixtureLoaderV1,stage:row.stage,signal:stop.signal,capture:async signal=>{const value=await fixtureCaptureV1(root)(signal);didCapture=true;if(row.abort==="capture")stop.abort(Error("cancelled"));return value;},load:async()=>({ok:true as const,milliseconds:0}),step:async name=>{if(row.abort!=="capture"&&name===row.abort)stop.abort(Error("cancelled"));}});
   await expect(action).rejects.toThrow("cancelled");expect(didCapture).toBe(true);expect(readSealedPointerV1(entry)).toBeUndefined();const stages=readdirSync(entry.directory).filter(name=>name.endsWith(".stage.json"));expect((db.query("select json_array_length(?) n").get(JSON.stringify(stages))as{n:number}).n).toBe(0);
  }finally{rmSync(root,{recursive:true,force:true});}
 }
});
