import {pathToFileURL} from "node:url";
const root="✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993/🏅️standards/🔖️1/🪆️subsets/✳️any";
const load=(path:string)=>import(pathToFileURL(`${process.cwd()}/${root}/${path}`).href);
const snap=await load("🧬️schema/📸️snapshot/🟦️.ts"),artifact=await load("🧬️schema/🟦️.ts"),mutation=await load("🧬️schema/🧬️mutations/🟦️.ts"),diff=await load("🧬️schema/🔺️diff/🟦️.ts");
for(const leaf of ["➕️insert-case","➖️remove-case","🔢️change-case-number","🔤️change-case-text","🏷️change-case-label-en","🏷️change-case-label-de","📇️change-case-entry-id"]){const p=`${process.cwd()}/${root}/🧪️tests/🧫️fixtures/🧬️mutations/${leaf}/✅apply/🔣️.`;for(const name of ["before","after"]){const x=await Bun.file(p+name+".json").json();snap.parseEn1993Snapshot(x);artifact.parseEn1993Artifact(x)}mutation.parseEn1993Mutation(await Bun.file(p+"mutation.json").json());diff.parseEn1993Diff(await Bun.file(p+"diff.json").json())}
console.log("Seven case vectors pass production snapshot, artifact, mutation and diff readers.");
