import {resolve,join} from "node:path";
const dir=import.meta.dir,rustc=resolve(".cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc");
for(const name of ["viewer-candidate-json.rs","viewer-candidate-assets-json.rs","viewer-scene-json-source-owned.rs","viewer-scene-bindings-json.rs","viewer-scene-json-turn.rs"]){const result=Bun.spawnSync([rustc,"--edition=2021","-Zunpretty=ast-tree",join(dir,name)],{stdout:"ignore",stderr:"inherit"});if(result.exitCode)process.exit(result.exitCode)}
console.log("Candidate asset modules passed Rust parse-only.");
