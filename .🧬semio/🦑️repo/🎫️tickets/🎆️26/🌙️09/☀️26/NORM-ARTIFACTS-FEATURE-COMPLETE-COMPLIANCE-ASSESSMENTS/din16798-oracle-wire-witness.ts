import {pathToFileURL} from "node:url";
const root="✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌬️din16798/🏅️standards/🔖️1/🪆️subsets/✳️any";
const load=(path:string)=>import(pathToFileURL(`${process.cwd()}/${root}/${path}`).href);
const snapshot=await load("🧬️schema/📸️snapshot/🟦️.ts"),mutation=await load("🧬️schema/🧬️mutations/🟦️.ts"),diff=await load("🧬️schema/🔺️diff/🟦️.ts");
const cases=[
 ["📅️change-vent-monthly-fan-evidence","✅apply"],["📅️change-vent-monthly-fan-evidence","🔄️replace"],
 ["🧹️clear-vent-monthly-fan-evidence","✅apply"],["🧹️clear-vent-monthly-fan-evidence","⏸️absent"],
 ["🗂️change-vent-inspection-evidence","✅apply"],["🗂️change-vent-inspection-evidence","🔄️replace"],
 ["🧽️clear-vent-inspection-evidence","✅apply"],["🧽️clear-vent-inspection-evidence","⏸️absent"],
 ["🌡️change-zone-local-thermal-comfort","✅apply"],["🧊️clear-zone-local-thermal-comfort","✅apply"],
 ["🗓️change-zone-hourly-comfort","✅apply"],["🧹️clear-zone-hourly-comfort","✅apply"],
];
for(const [leaf,scenario] of cases){
 try {
 const base=`${process.cwd()}/${root}/🧪️tests/🧫️fixtures/🧬️mutations/${leaf}/${scenario}/🔣️.`;
 snapshot.parseDin16798Snapshot(await Bun.file(base+"before.json").json());
 snapshot.parseDin16798Snapshot(await Bun.file(base+"after.json").json());
 mutation.parseDin16798Mutation(await Bun.file(base+"mutation.json").json());
 diff.parseDin16798Diff(await Bun.file(base+"diff.json").json());
 } catch(e) { console.error(`${leaf}/${scenario}: ${String(e).slice(0,600)}`); process.exit(1); }
}
console.log(`${cases.length} neutral scenarios pass the actual snapshot, mutation and sparse-diff wire readers.`);
