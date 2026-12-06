import {readFileSync} from "node:fs";
import {scriptExportsV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔬️typecheck/🧾️declarations/🟦️.ts";
const f=process.argv[2]!;const t=scriptExportsV1(readFileSync(f,"utf8"));console.log([...t.names.keys()]);
