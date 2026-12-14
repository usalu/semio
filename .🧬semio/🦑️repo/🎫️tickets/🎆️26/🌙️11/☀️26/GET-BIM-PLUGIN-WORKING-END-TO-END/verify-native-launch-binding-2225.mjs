import ts from "typescript";
import assert from "node:assert/strict";
import {Database} from "bun:sqlite";
import {readFileSync as r} from "node:fs";
import {join,resolve} from "node:path";
const t=import.meta.dir,stage=join(t,"🗑️generated","bim-native-launch-binding-2225");
const sha=x=>new Bun.CryptoHasher("sha256").update(x).digest("hex");
const index=r(join(stage,"manifest.json"));assert.equal(sha(index),"94c2d83df8373a377394a80e0efc12361dcb82d81a9a4895dbdebead5ac5f2b7");
const sources=JSON.parse(index).map(([p,pre,post])=>{
 assert.equal(sha(r(p)),pre);const b=r(join(stage,"objects",post));assert.equal(sha(b),post);
 const node=ts.createSourceFile(p,b.toString("utf8"),ts.ScriptTarget.Latest,true);
 assert.deepEqual(node.parseDiagnostics,[]);return node;
});
function declaration(src,name) {
 const node=src.statements.find(x=>ts.isFunctionDeclaration(x)&&x.name?.text===name);
 assert.ok(node,name);return node.getText(src);
}
function compile(src,name,ports) {
 const code=ts.transpileModule(declaration(src,name).replace(/^export /,""),{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None},reportDiagnostics:true});
 assert.deepEqual(code.diagnostics,[]);
 return new Function(...Object.keys(ports),code.outputText+";return "+name)(...Object.values(ports));
}
const [,renderer,planner,runner]=sources;
const prepare=declaration(planner,"serveExistingNativePlaygroundV1");
assert.ok(prepare.includes('[variant, mode], rendererBinding)'));
assert.ok(prepare.indexOf("judgeNativeServeExistingPairV1") < prepare.indexOf("await runRunScript("));
const cases=JSON.parse(r(join(t,"native-launch-binding-2225.vectors.json"))).cases;
const db=new Database(":memory:");
for(const row of cases){
 const inv={control:{signal:new AbortController().signal}},phase={};
 const events=[],project={playgrounds:[{variant:"bim",assets:[],nativeHost:row.explicit?"custom":undefined}]};
 const custodyPath="/staged/renderer";
 const withPublishedNativeRendererContractV1=compile(renderer,"withPublishedNativeRendererContractV1",{
  process,join,readHostGuestContractIdentityV1:()=>{},
  withRepositoryPublishedCargoExecutableV1:(_,name,_workspace,actualMode,actualInvocation,actualPhase,body,options)=>{
   assert.equal(name,process.platform==="win32"?"semio-wgpu-native.exe":"semio-wgpu-native");
   assert.equal(actualMode,"prototype");assert.equal(actualInvocation,inv);assert.equal(actualPhase,phase);
   assert.equal(typeof options.readPublication,"function");events.push("held");
   return body({path:custodyPath,receipt:{digest:row.actual.executableDigest},publication:row.actual.digest===null?undefined:{digest:row.actual.digest}},phase);
  }
 });
 const run=compile(runner,"runRunScript",{
  selection:()=>({variant:"bim",profile:"prototype",axes:[]}),readNativeCallerAuthorityV1:()=>({original:{buildMode:"prototype"}}),
  withPlaygroundSessionV1:(_repo,_inv,_variant,body)=>body({},project,phase),
  withNativeRuntimeV1:(_repo,_inv,_variant,_control,body)=>body("/runtime",{},phase),
  createRequestedIssuedResourceControlV1:()=>phase,readNativeLaunchDeclarationV1:()=>({}),selectNativeLaunchDeclarationV1:()=>({}),
  nativeLaunchDeclaration:{},nativeLaunchEnvironmentV1:()=>({}),process,resolve,existsSync:()=>true,
  playgroundNativeHostArtifactV1:(_repo,host)=>host?"/custom/renderer":undefined,
  withPublishedNativeRendererContractV1,
  withNativeRendererBinaryV1:(_pkg,_profile,_repo,_inv,control,body)=>{events.push("ordinary");return body("/ordinary/renderer",control);},
  runNativeSession:async(binary,args,_env,_repo,invocation,control)=>{
   assert.equal(invocation,inv);assert.equal(control,phase);
   assert.deepEqual(args,["--plugin","bim"]);
   events.push(binary);
  }
 });
 const expected=row.expected??undefined;
 const sql=db.query("SELECT ? = 0 OR (? = 0 AND ? IS ? AND ? IS ?) AS allowed");
 const oracle=Boolean(sql.get(expected?1:0,row.explicit?1:0,expected?.executableDigest??null,row.actual.executableDigest,expected?.digest??null,row.actual.digest).allowed);
 assert.equal(oracle,row.launch,row.name);
 const turn=run({root:"/pkg",repoRoot:"/repo",invocation:inv},["bim","prototype"],expected);
 if(oracle)await turn;else await assert.rejects(turn,/changed before launch/);
 const launched=events.filter(x=>x.startsWith("/"));
 assert.deepEqual(launched,oracle?[row.explicit?"/custom/renderer":expected?custodyPath:"/ordinary/renderer"]:[],row.name);
 assert.equal(events.includes("held"),!!expected&&!row.explicit,row.name);
 console.log(row.name);
}
db.close();
