import {readFile,stat} from "node:fs/promises";
import {resolve} from "node:path";
import {createHash} from "node:crypto";
const root="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity",paths=[`${root}/📏️decision/🟦️.ts`,`${root}/🎫️gate/🟦️.ts`,`${root}/🟦️.ts`];
for(const p of paths){const data=await readFile(p),s=await stat(p);console.log(JSON.stringify({path:p,sha256:createHash("sha256").update(data).digest("hex"),modified:s.mtime.toISOString(),occurrences:data.toString().split("describeHostHolderCommandV1").length-1}));}
const module=await import(resolve(paths[0]));console.log(JSON.stringify({decisionExport:typeof module.describeHostHolderCommandV1,foreignExport:typeof module.describeForeignHostGrantV1}));
