import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, open, readFile } from "node:fs/promises";
import { join } from "node:path";
import { setTimeout as delay } from "node:timers/promises";
import { requireJavascriptLocksInSyncV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🔒️lock-sync/🟦️.ts";

const root=process.cwd(),ticket=import.meta.dirname,generated=join(ticket,"🗑️generated");
const stagedChecks=["20261228T054114542Z-60577-uz31ws"];
const livePrerequisites=["20261228T051150604Z-74338-bn9dce","20261228T025720971Z-18852-t8skif"];
const stop=new AbortController();
const interrupt=()=>stop.abort();
process.once("SIGINT",interrupt);
process.once("SIGTERM",interrupt);

async function checkedRun(args:string[],logName:string,env=process.env) {
  const file=await open(join(generated,logName),"wx");
  try{
    const child=Bun.spawn(["repo",...args],{cwd:root,stdin:"ignore",stdout:file.fd,stderr:file.fd,env,signal:stop.signal});
    assert.equal(await child.exited,0,args[0]+" did not complete successfully");
  }finally{await file.close();}
}

async function waitForAccepted(predecessors:readonly string[]) {
  while(true){
    const states=await Promise.all(predecessors.map(async id=>{
      const record=JSON.parse(await readFile(join(root,".cache","f","runs",id,"run.json"),"utf8"));
      assert.equal(record.id,id);
      if(record.state!=="running"){
        assert.equal(record.state,"finished",id+" is not accepted");
        assert.equal(record.exitCode,0,id+" did not pass");
      }
      return record.state;
    }));
    if(states.every(state=>state==="finished"))break;
    await delay(20_000,undefined,{signal:stop.signal});
  }
}

try {
  console.log("Waiting for the exact combined source tests before reserving native build memory.");
  await waitForAccepted(stagedChecks);
  await checkedRun(["capacity","run","--memory=2048","--cpu=1","--","repo","stage","cargo",join(generated,"lr"),"--store=shared","--configuration=prototype","--language=en","--","test","--manifest-path","🧰️framework/Cargo.toml","-p","semio-framework-editor","-p","semio-framework-canvas-scene","--lib","utf8"],"ls-native-tests.log");
  const canvasTests=await readFile(join(generated,"ls-native-tests.log"),"utf8");
  assert.match(canvasTests,/test .*utf8_label_offsets_share_the_same_boundary_on_every_target \.\.\. ok/);
  assert.match(canvasTests,/test .*utf8_offsets_and_tspans_preserve_the_fixture_text \.\.\. ok/);
  console.log("Waiting for the verified Bun locks and preview source landing.");
  await waitForAccepted(livePrerequisites);
  requireJavascriptLocksInSyncV1(root,undefined,process.env);
  await checkedRun(["tools","exec","--light","bun","--",join(ticket,"prepare-jack-landing.ts"),"--write","ls"],"ls-stage.log");
  const candidate=join(generated,"ls");
  const state=JSON.parse(await readFile(join(candidate,"stage.json"),"utf8"));
  assert.equal(state.id,"ls");
  await checkedRun(["land",candidate],"ls-live-land.log");

  const pins=JSON.parse(await readFile(join(ticket,"jack-lr-landing-pins.json"),"utf8"));
  const verifyLive = async () => {
  for (const [file,expected] of Object.entries(pins.items)){
    assert.equal(createHash("sha256").update(await readFile(join(root,file))).digest("hex"),expected,file);
  }
  const exact=JSON.parse(await readFile(join(generated,"lr","stage.json"),"utf8"));
  for(const file of exact.deletes)await assert.rejects(lstat(join(root,file)),{code:"ENOENT"});
  };
  await verifyLive();
  console.log("The live checkout matches the complete tested Jack release source and deletion inventory.");
  const flowRun="20261228T052908661Z-27541-o8zgz3";
  while (JSON.parse(await readFile(join(root,".cache","f","runs",flowRun,"run.json"),"utf8")).state==="running") {
    await delay(20_000,undefined,{signal:stop.signal});
  }
  await checkedRun(["./📜️script.ts","dev","browser-tools","surface","editor","graph","flow-browser"],"ls-renderers-release.log",{...process.env,SEMIO_BUILD_MODE:"release"});
  await verifyLive();
  const published=join(root,".cache","b","p","m","browser","release","wasm-packages","901f7777ac37d0b41cc143fe");
  const digest = async () => createHash("sha256").update(await readFile(join(published,"framework_editor_bg.wasm"))).digest("hex");
  const expected = await digest();
  assert.notEqual(expected,"9517b01ae6f1634db56ea8d7cd2a242c6ad83b0d4ddae102d552be90aa931d46");
  for(const name of ["offset","range","span","edit","vertical","reset"]){
    await checkedRun(["tools","exec","--light","bun","--",join(ticket,"editor-wasm-unicode.ts"),published,name],"ls-editor-wasm-"+name+".log");
    assert.equal(await digest(),expected);
  }
  for(const name of ["diagnostic","point","placeholder","occurrence","token"]){
    await checkedRun(["tools","exec","--light","bun","--",join(ticket,"editor-wasm-render.ts"),name,published],"ls-editor-render-"+name+".log");
    assert.equal(await digest(),expected);
  }
  await verifyLive();
  console.log("All eleven UTF-8 interaction and render reproductions passed on freshly published editor WebAssembly "+expected);
}finally{
  process.removeListener("SIGINT",interrupt);
  process.removeListener("SIGTERM",interrupt);
}
