import {createHash} from "node:crypto";
import {existsSync,readFileSync} from "node:fs";
import {relative,resolve} from "node:path";
import {uiUpdates} from "./ifc2x3-direct-material-ui.ts";
const pins=[
 ["material_2x3.ts",null,"296d5614ba52b11d389c5e44bf5106a00e029271ab3987480bd74f9f1fbced40"],
 ["🪟️details/name-owner.ts","a5f47d6fc1213f454a81266af098e363ddccefc8243fbae46b336755839e40d4","2951110df14a607cdb9b558da26418f85d3d7601a01a20e36bbab4e9a0d1898f"],
 ["app.ts","b0a29dd2bbfd0d69c9c92afc9daf47f4eef3827551fb2dbdd1a6959781879112","2ecd8fbd922c031e3ec5dcaa1fdfe67cbdb616922f2ae041f79a6bc306bdf0e3"],
 ["edition.ts","b1b4fa46539a37302f09687c37dc4686658577b38ae6fc233b17cc16ef505210","fde45961769badb7d56a93fb23221b16df2b5b0534d4b3dc438910b655e6d8cd"],
 ["edition-worker.ts","0274cb4c5d3d2422bf993f38e9c43162fcd0996816da8c68372aa4f4982f9634","57f201e9eefb9dc4f5d4a9e057c0a4478b75b4a93ab67a0bb367b8703ea07913"],
 ["draft-replay.ts","c826554ab1cec28245086ade8ec7d905df9aa94dde20cc3e4df2c0b4b152a0dc","d9150026c19e05f131ac86ffccd3ceea697ba8a8d703bc7f4a3c8b38cbf7da64"],
 ["material-panel.ts","89d28f705b082469264c349428ed295f5a04f58fb67d4232a66b8aed74ed4457","fe4cb7bfc6d29d523b0a58aa270954b31262bb0e88070195cdde54160da2ab7f"],
 ["material-inspector.ts","9314474a80a9ea2366115be8856e37ad0665c5be5c4c4efb801e4d3fe4799e05","4ade35606c54c66a8a596dd205952453e8335d978b7df1c917151422f2ac6c5e"],
] as const;
const renderer=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/render.ts"),hash=(value:string|Uint8Array)=>createHash("sha256").update(value).digest("hex");
/** 🧱 Verify the R309 source custody before producing the material update map. */
export function guardedMaterialUpdates(){if(hash(readFileSync(renderer))!=="ab4c832fc79bd34e31f5cb3483959485f97c95033931e3a59dd1a5081b5cdced")throw Error("material renderer preimage");const updates=uiUpdates();if(updates.size!==pins.length)throw Error("material plan size");let index=0;for(const [file,after] of updates){const [suffix,before,post]=pins[index++]!,actual=existsSync(file)?hash(readFileSync(file)):null;if(!file.replaceAll(String.fromCharCode(92),"/").endsWith(suffix)||actual!==before||hash(after)!==post)throw Error("material plan mismatch: "+suffix)}return updates}
export const plan=[...guardedMaterialUpdates()].map(([file,after],index)=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:pins[index]![1],after:pins[index]![2],bytes:Buffer.byteLength(after)}));
