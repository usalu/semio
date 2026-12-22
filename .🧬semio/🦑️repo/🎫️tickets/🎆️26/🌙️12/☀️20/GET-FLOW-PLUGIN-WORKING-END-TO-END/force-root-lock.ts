import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd(),load=(path:string)=>import(pathToFileURL(join(root,path)).href);
const routing=await load("🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts");
const owner=await load("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🔒️lock/🟦️.ts");
await routing.receiveScriptProcessInvocation(process.env,async (invocation:unknown)=>{
 const control=routing.createIssuedResourceControlV1(invocation,"ticket:root-lock-check",0);
 const outcome=await owner.ensureRepositoryCargoLockV1({workspaceRoot:root,cwd:root,program:"cargo",prefix:[],args:["metadata","--manifest-path",join(root,"Cargo.toml")],environment:{...process.env,CARGO_HOME:join(root,".cache/b/r/m/cargo/home"),CARGO_NET_OFFLINE:"true"},control,force:true,refresh:false});
 console.log(JSON.stringify({outcome}));
});
