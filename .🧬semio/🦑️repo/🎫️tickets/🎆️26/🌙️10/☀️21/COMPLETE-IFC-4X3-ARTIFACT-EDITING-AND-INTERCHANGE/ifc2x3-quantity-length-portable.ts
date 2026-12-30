import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {relative} from "node:path";
import {quantityIntegrationUpdates} from "./ifc2x3-quantity-length-integration-overlay.ts";
const pins=[
 ["positive_length_2x3.ts","444ea200c95ed16dcbfe62b2f708662b540b128854cbb8b43affce98bcdff264","148057328bf1e2ceb7e14b6d2871c1b1009021814312b43dbc8e4c628065f191"],
 ["private_label.ts","582ecc4329d7bbcaca0089aa5ad7cdb95fcc595953bb847525ecbb77f0c56f3c","d7737af692b2c21a44d8a1b984a4e78fd226d0af6713d2e99f5713f2b7913f9a"],
 ["🪟️details/name-owner.ts","229d9347c1923dc9fb300c7311d70e2bbab70451b642fd0753b801b4183c541d","916df282f86928d518501b2cb6ce6a211e74fb9d4ddc0459a57f0d0dfb7f1396"],
 ["✳️any/🚪️io/name-owner.ts","4f799c0b5f8a7e7ce5eff247e514b745418af0b128262eecc6047caa1c793113","51c4395cb74b28125dc479102039429b3ae85064d041be957c5566d3a10c5797"],
 ["source-edits.ts","64d213de4793c8f834c7e32dce87a92cf816cb768955501453a3485ec7e777d1","d4677b873d983546047576904c4604e3bb4d9634d6bdfaff46a9a8429d1b97da"],
 ["edition-source.ts","700e478b9ea3f25f7962aeefaa0df33a9d01910dce06b8fc8f8642c8f9a5e130","5432fc7de65fdf42d15ed69e580c0c8e3a4f247866652e6d4c75f82deb7afad4"],
 ["app.ts","da02ea8526199ea6488b3ccfa02365ef3c9f254fb486b5b8aae6fbf69522002f","3b642ee5cee7efe1b5ed5b49f7252053f3eb42e2ed876f73b6553156ca835015"],
 ["earlier-property-panel.ts","4a91f45ccb3a077d0bb4387ceac38c74b6808b2b5d71f1c812ff945c868aa525","e5aed86fa31ff8d8620b1aaba17422aafbeeb3f98b8921ade81e2395b4092893"],
 ["earlier-property-scalar-ui.ts","92a8f5e2573b5536461926ae61acc3995bb13a26fd2e270997e6fb3e9fed5833","e2a78da6f487477f39d9e221d91149294b4cbd095af4103d5666cf0e5099e601"],
 ["edition.ts","f31ec900196040ae993124830007e862160de72704f5de0b39f1b551a0b4e1cc","dd99cfc3727ddb72d2a23fe92c8e19cd5eefe516a6b70eafe0bb401dde694f6a"],
 ["edition-worker.ts","630880c436839719d94705d3edb9394f01bb8cc79a2fca7af2797166a8d0ba9f","6998d00487a58235335df1070a9485afbd69ca3e9f13dc425f6708127885aa22"],
 ["draft-replay.ts","088add7f7832df45826abbd616d0f1034ab529673cc8884b8d557be509bfbd0d","41f416814f1ccdbefe5d4e8aae47d32e7eb5df3fe642200205d6217688482c48"],
] as const;
const hash=(value:string|Uint8Array)=>createHash("sha256").update(value).digest("hex");
/** 📏 Produce only the frozen, verified quantity update map. */
export function guardedQuantityUpdates(){const updates=quantityIntegrationUpdates();if(updates.size!==pins.length)throw Error("quantity plan size");let index=0;for(const [file,after] of updates){const [suffix,before,post]=pins[index++]!;if(!file.replaceAll(String.fromCharCode(92),"/").endsWith(suffix)||hash(readFileSync(file))!==before||hash(after)!==post)throw Error("quantity plan mismatch: "+suffix)}return updates}
export const plan=[...guardedQuantityUpdates()].map(([file,after],index)=>({file:relative(process.cwd(),file).replaceAll(String.fromCharCode(92),"/"),before:pins[index]![1],after:pins[index]![2],bytes:Buffer.byteLength(after)}));
