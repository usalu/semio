import {join,resolve,dirname} from "node:path";
import {fileURLToPath} from "node:url";
import {spawnSync} from "node:child_process";
import {mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {homedir} from "node:os";
const root=process.cwd(),ticket=dirname(fileURLToPath(import.meta.url)),generated=join(ticket,"🗑️generated"),target=join(generated,"mutation-inventory-target"),build=join(generated,"mutation-inventory-build"),toolchain=join(homedir(),".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin"),manifest=resolve("✏️s/🔌️plugins/🎥️shooting/🏭️bridge/Cargo.toml");
const env={...process.env,CARGO_HOME:join(generated,"native-registry"),CARGO_TARGET_DIR:target,CARGO_BUILD_BUILD_DIR:build,CARGO_BUILD_JOBS:"1",RUSTC:join(toolchain,"rustc"),RUSTC_WRAPPER:"",RUSTC_WORKSPACE_WRAPPER:""};
mkdirSync(generated,{recursive:true});
const compiled=spawnSync(join(toolchain,"cargo"),["build","--offline","--locked","--manifest-path",manifest,"--bin","semio-shooting-mutation-bridge"],{cwd:root,env,stdio:"inherit"});
if(compiled.error||compiled.status!==0)throw Error("native diagnostic build failed: "+(compiled.error??compiled.status));
const base=resolve("✏️s/🔌️plugins/🎥️shooting/🗿️artifacts/🎥️shooting/🏅️standards/🔖️1/🪆️subsets/✳️any"),surfaces=["","✏️editor/🎚️config","✏️editor/👥️presence"],results=[];
for(const surface of surfaces){
 const lane=surface?surface.endsWith("config")?"config":"presence":"document",args=["list-mutations","s.shooting.shooting","1","any",...(surface?[surface]:[])],run=spawnSync(join(target,"debug/semio-shooting-mutation-bridge"),args,{cwd:root,env,encoding:"utf8",maxBuffer:16777216});
 writeFileSync(join(generated,"mutation-inventory-"+lane+".json"),run.stdout??"");
 if(run.error||run.status!==0)throw Error(lane+" bridge failed: "+(run.error??run.stderr??run.status));
 const actual=JSON.parse(run.stdout),source=JSON.parse(readFileSync(join(base,surface,"🔮️oracles/🔣️.json"),"utf8")),expected=source.mutationManifests.filter(m=>m.artifact==="s.shooting.shooting"&&m.standard==="1"&&m.subset==="any"&&(m.surface??"")===surface);
 if(expected.length!==1)throw Error(lane+" manifest is not unique");
 const a=actual.mutations.map(m=>({id:m.id,variant:m.variant,outcomes:[...m.outcomes].sort()})).sort((x,y)=>x.id.localeCompare(y.id)),e=expected[0].mutations.map(m=>({id:m.id,variant:m.productionDispatch.variant,outcomes:[...m.outcomes].sort()})).sort((x,y)=>x.id.localeCompare(y.id));
 if(actual.schema!=="semio.repository-test.runtime-inventory/v2"||actual.artifact!==expected[0].artifact||actual.standard!=="1"||actual.subset!=="any"||(actual.surface??"")!==surface||new Set(a.map(x=>x.id)).size!==a.length||JSON.stringify(a)!==JSON.stringify(e))throw Error(lane+" runtime descriptors differ from authored manifest: "+JSON.stringify({actual:a,expected:e}));
 results.push({lane,mutations:a.length});
}
console.log(JSON.stringify({diagnostic:"direct-native-no-managed-receipt",results}));
