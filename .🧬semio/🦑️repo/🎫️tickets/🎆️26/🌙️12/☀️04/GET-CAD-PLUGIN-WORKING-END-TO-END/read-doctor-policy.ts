import {readFileSync} from "node:fs";
import {join} from "node:path";
const root=process.cwd(),p=join(root,"🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/📁️directory/🧬️schema/🔣️.json"),j=JSON.parse(readFileSync(p,"utf8"));
console.log(JSON.stringify(j.definitions.Protocol.const));
