import {pathToFileURL} from "node:url";
const root="✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any";
const load=(path:string)=>import(pathToFileURL(`${process.cwd()}/${root}/${path}`).href);
const snapshot=await load("🧬️schema/📸️snapshot/🟦️.ts"),mutation=await load("🧬️schema/🧬️mutations/🟦️.ts"),diff=await load("🧬️schema/🔺️diff/🟦️.ts");
for(const scenario of ["✅apply","🧹clear","🟰noop","❓gone"]){
 const base=`${process.cwd()}/${root}/🧪️tests/🧫️fixtures/🧬️mutations/🌀change-zone-fan-schedule/${scenario}/🔣️.`;
 snapshot.parseDin18599Snapshot(await Bun.file(base+"before.json").json());
 snapshot.parseDin18599Snapshot(await Bun.file(base+"after.json").json());
 mutation.parseDin18599Mutation(await Bun.file(base+"mutation.json").json());
 if(scenario!=="❓gone")diff.parseDin18599Diff(await Bun.file(base+"diff.json").json());
}
console.log("Four fan-schedule scenarios pass actual snapshot, mutation and sparse-diff readers.");
