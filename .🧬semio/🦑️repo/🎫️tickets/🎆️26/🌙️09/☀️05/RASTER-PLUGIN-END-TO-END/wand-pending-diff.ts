import {createTwoFilesPatch} from "diff";
import config from "./wand-pending-candidate.vitest";

const root="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖌️Paint2dHost/✍️editing/";
const files=[root+"🟦️.tsx",root+"🧪️tests/🖱️selection-focus/🟦️.tsx",root+"🧪️tests/🧫️fixtures/🖱️selection-focus/🔣️.json"];
process.env.WAND_CANDIDATE="1";
const plugin=(config as any).plugins[0];
let patch="";
for(const file of files){const original=await Bun.file(file).text(),candidate=plugin.transform(original,file);if(typeof candidate!=="string")throw new Error(`Missing candidate: ${file}`);patch+=createTwoFilesPatch(file,file,original,candidate,"baseline","candidate");}
const out=new URL("./🗑️generated/wand-pending.patch",import.meta.url);
await Bun.write(out,patch);
console.log(`Wrote ${out.pathname}`);
