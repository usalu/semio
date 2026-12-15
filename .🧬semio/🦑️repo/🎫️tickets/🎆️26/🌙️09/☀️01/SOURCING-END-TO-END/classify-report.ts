import {readFileSync} from "node:fs";
import {failureLineV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts";
import {elideLineV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🩺️failure-diagnosis/🟦️.ts";
const text=readFileSync(process.argv[2]!,"utf8");
const rows=text.split("\n").filter(l=>/^\| prototype-\d+-lean \| /.test(l)).map(l=>l.replace(/^\| prototype-\d+-lean \| /,"").replace(/ \|$/,""));
for(const n of [400,600,1000]){for(const r of rows){const e=elideLineV1(r.trim(),n);const f=failureLineV1(e);if(f===false)console.log(n,"FALSE:",e.slice(0,140),"...",e.slice(-60));}}
