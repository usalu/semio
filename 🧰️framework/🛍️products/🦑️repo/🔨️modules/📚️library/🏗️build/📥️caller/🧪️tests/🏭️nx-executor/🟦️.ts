/** 🏭️ Contract: an Nx task executor issued inside a command snapshot receives its native owner capability with the original checkout, from the `repo` caller through the Nx child caller and the birth of the Nx process (the plugin dispatcher itself is covered by the Nx plugin test) (rows `originalRootCases` of the Nx plugin fixture, independent `path.relative` oracle, Ajv). */
import {afterAll,expect,test} from "bun:test";
import {mkdirSync,mkdtempSync,realpathSync,rmSync,writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join,relative} from "node:path";
import Ajv from "ajv";
import fixture from "../../../../⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧪️tests/🧫️fixtures/📥️native-caller.json";
import nxSchema from "../../../../⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🧬️schema/📥️native-caller.json";
import {nativeNxChildEnvironmentV1} from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️caller/🟦️.ts";
import {createScriptProcessEnvelope,withScriptProcessEnvelope} from "../../../../../../../../🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import {createNativeBuildCallerCapabilitiesV1} from "../../🟦️.ts";
import {projectOwnedNxProcessEnvelopeV1} from "../../../🔧️tools/🧶️nx/📨️envelope/🟦️.ts";
import {readNativeCallerAuthorityV1,sameCallerCheckoutV1} from "../../../../⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🟦️.ts";

const base=realpathSync(mkdtempSync(join(tmpdir(),"nx-executor-origin-"))),roots={live:join(base,"live"),lane:join(base,"lane"),other:join(base,"other")};
for(const path of Object.values(roots))mkdirSync(path,{recursive:true});
afterAll(()=>rmSync(base,{recursive:true,force:true}));
const token=(path:string)=>path==="/live"||path.startsWith("/live/")?join(roots.live,path.slice(5)):path==="/lane"||path.startsWith("/lane/")?join(roots.lane,path.slice(5)):path==="/other"?roots.other:path==="/lane-other"?roots.lane+"-other":path==="/live-other"?roots.live+"-other":path==="/foreign"||path==="/foreign-lane"?join(base,path.slice(1)):base;

test("an Nx task born in a command snapshot keeps the original checkout of its repo caller",async()=>{
 const admit=new Ajv({strict:true}).compile(nxSchema),run=["run",fixture.selected];
 for(const row of fixture.originalRootCases){
  const root=token(row.root),original=row.originalRoot===null?root:token(row.originalRoot),environment:Record<string,string>={SEMIO_BUILD_MODE:"prototype"};
  if(row.receipt){const file=join(base,"receipt.json");writeFileSync(file,JSON.stringify({version:1,digest:"sha256:"+"b".repeat(64),liveRoot:token(row.receipt.liveRoot),snapshotRoot:token(row.receipt.snapshotRoot)}));environment.SEMIO_SOURCE_SNAPSHOT="sha256:"+"b".repeat(64);environment.SEMIO_SOURCE_SNAPSHOT_RECEIPT=file;}
  const repoCaller=createNativeBuildCallerCapabilitiesV1(root,run,"nx",environment),caller={...repoCaller,launches:[...repoCaller.launches,["nx",...run]]};
  const parent=createScriptProcessEnvelope({version:1,owner:"nx-executor-original-root",maximumElapsedMilliseconds:60000},caller,Date.now());
  await withScriptProcessEnvelope(parent,async invocation=>{
   const child=projectOwnedNxProcessEnvelopeV1(root,invocation,run);
   expect((child.capabilities as {originalRoot?:string}).originalRoot??null,row.id+" child").toBe(row.originalRoot===null?null:original);
   const born=nativeNxChildEnvironmentV1(root,child,run,{...environment,CARGO_TARGET_DIR:caller.native.artifactDirectory,CARGO_NET_OFFLINE:String(caller.native.network.offline)}),issued=JSON.parse(born.SEMIO_SCRIPT_PROCESS_INVOCATION!).capabilities;
   expect(admit(issued),row.id+JSON.stringify(admit.errors)).toBe(true);expect(issued.originalRoot??null,row.id+" executor").toBe(row.originalRoot===null?null:original);
   const authority=readNativeCallerAuthorityV1(issued);expect(authority.role).toBe("build-orchestration");expect(authority.originalRoot).toBe(original);
   for(const[path,same]of Object.entries(row.same)as[string,boolean][]){const target=token(path);expect(sameCallerCheckoutV1(authority.original,target),row.id+" "+path).toBe(same);expect([root,original].some(held=>relative(held,target)===""),row.id+" oracle "+path).toBe(same);}
  });
 }
});
