import {canonicalGoOverlayV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧩️units/⌨️command/🟦️.ts";
import {existsSync} from "node:fs";
const root=process.argv[2]!,out=process.argv[3]!,modules=process.argv.slice(4).filter(path=>existsSync(path));
const o=await canonicalGoOverlayV1(root,modules);
await Bun.write(out,JSON.stringify({Replace:o.replace}));
console.log(modules.length+" modules, "+Object.keys(o.replace).length+" replacements");
