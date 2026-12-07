/** 🔬️ Observe the actual workspace journal and its covered scoped search answer. */
import {join} from "node:path";
import {pathToFileURL} from "node:url";
const root=process.cwd();
const src=path=>pathToFileURL(join(root,path)).href;
const {changeJournalDirectoryV1,connectChangeJournalV1}=await import(src("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/📜️journal/🟦️.ts"));
const {readChangeStateV1,changeHeartbeatAgeV1}=await import(src("🧰️framework/🔨️modules/📁️filesystem/🧾️observation/📜️changes/🟦️.ts"));
const directory=changeJournalDirectoryV1(root),state=readChangeStateV1(directory);
if(!state){console.log(JSON.stringify({kind:"no-state"}));process.exit(0);}
const scope="🧰️framework/🛍️products/🦑️repo/🔨️modules/🗂️codebase/🚶️walk";
const age=changeHeartbeatAgeV1(directory);
const observed={scope,backend:state.backend,trust:state.trust,ready:state.ready,age,exclusions:state.exclude};
if(!state.ready||state.trust!=="exact"||age>=5000){console.log(JSON.stringify({kind:"no-live-exact-service",...observed}));process.exit(0);}
const result=await connectChangeJournalV1(root).cursorCovered([scope],{rooted:[],names:[]},AbortSignal.timeout(6000));
console.log(JSON.stringify({kind:"scoped-coverage",...observed,result}));
