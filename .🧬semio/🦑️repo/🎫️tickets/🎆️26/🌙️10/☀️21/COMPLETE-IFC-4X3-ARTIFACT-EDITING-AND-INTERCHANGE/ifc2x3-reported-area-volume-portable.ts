import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {relative} from "node:path";
import {integrationUpdates} from "./ifc2x3-reported-area-volume-overlay.ts";
const pins=[
 ["positive_length_2x3.ts","148057328bf1e2ceb7e14b6d2871c1b1009021814312b43dbc8e4c628065f191","738b9ff47716a3afe9833eb46455391882d5b01e1ee4eb2cc532e420e4c99d94"],
 ["private_label.ts","d7737af692b2c21a44d8a1b984a4e78fd226d0af6713d2e99f5713f2b7913f9a","78742c873b16c5888f985d0262cca34a4e00be009a747b74c520951297ac6750"],
 ["🪟️details/name-owner.ts","916df282f86928d518501b2cb6ce6a211e74fb9d4ddc0459a57f0d0dfb7f1396","a5f47d6fc1213f454a81266af098e363ddccefc8243fbae46b336755839e40d4"],
 ["✳️any/🚪️io/name-owner.ts","51c4395cb74b28125dc479102039429b3ae85064d041be957c5566d3a10c5797","05411fbffc7fa90300268317fd0ca06f56c2f1ea7969c31238c8a0ffb91e1171"],
 ["source-edits.ts","d4677b873d983546047576904c4604e3bb4d9634d6bdfaff46a9a8429d1b97da","d2a49009ae88e83eaf3653558e144c4b8c471c2faa94583046865d13dcea5063"],
 ["edition-source.ts","5432fc7de65fdf42d15ed69e580c0c8e3a4f247866652e6d4c75f82deb7afad4","6441a092989627ac35277fa775295a245478fd187fc820a042fbdfccb61f61aa"],
 ["app.ts","3b642ee5cee7efe1b5ed5b49f7252053f3eb42e2ed876f73b6553156ca835015","b0a29dd2bbfd0d69c9c92afc9daf47f4eef3827551fb2dbdd1a6959781879112"],
 ["earlier-property-panel.ts","e5aed86fa31ff8d8620b1aaba17422aafbeeb3f98b8921ade81e2395b4092893","41ff216663f20742451cd4803a421b998b9f3136166a34a55e3e8d0681cbbef6"],
 ["earlier-property-scalar-ui.ts","e2a78da6f487477f39d9e221d91149294b4cbd095af4103d5666cf0e5099e601","89833d5c76230ab95febb97d743067aaf4ea548de7a69a417ae6cb04360ff75d"],
 ["edition.ts","dd99cfc3727ddb72d2a23fe92c8e19cd5eefe516a6b70eafe0bb401dde694f6a","b1b4fa46539a37302f09687c37dc4686658577b38ae6fc233b17cc16ef505210"],
 ["edition-worker.ts","6998d00487a58235335df1070a9485afbd69ca3e9f13dc425f6708127885aa22","0274cb4c5d3d2422bf993f38e9c43162fcd0996816da8c68372aa4f4982f9634"],
 ["draft-replay.ts","41f416814f1ccdbefe5d4e8aae47d32e7eb5df3fe642200205d6217688482c48","c826554ab1cec28245086ade8ec7d905df9aa94dde20cc3e4df2c0b4b152a0dc"],
] as const;
const hash=(value:string|Uint8Array)=>createHash("sha256").update(value).digest("hex");
/** 📐 Produce only the frozen, verified reported-quantity update map. */
export function guardedReportedQuantityUpdates(){const updates=integrationUpdates();if(updates.size!==pins.length)throw Error("reported quantity plan size");let index=0;for(const [file,after] of updates){const [suffix,before,post]=pins[index++]!;if(!file.replaceAll(String.fromCharCode(92),"/").endsWith(suffix)||hash(readFileSync(file))!==before||hash(after)!==post)throw Error("reported quantity plan mismatch: "+suffix)}return updates}
export const plan=[...guardedReportedQuantityUpdates()].map(([file,after],index)=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:pins[index]![1],after:pins[index]![2],bytes:Buffer.byteLength(after)}));
