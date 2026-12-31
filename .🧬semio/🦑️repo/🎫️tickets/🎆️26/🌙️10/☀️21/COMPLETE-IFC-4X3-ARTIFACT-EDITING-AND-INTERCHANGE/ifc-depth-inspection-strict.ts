/** ✅ Type-checks the exact combined inspection candidate. */
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {dirname,join,relative} from "node:path";
import {app,inspectionTransportSources} from "./ifc-depth-inspection-transport.ts";
import {apply} from "./ifc-r336-overlay.ts";
import {standaloneReleaseCommand} from "./ifc-standalone-release-command.ts";
const updates=inspectionTransportSources(apply(readFileSync(app,"utf8"))),hash=(text:string)=>createHash("sha256").update(text).digest("hex"),plan=[...updates].map(([file,text])=>({file:relative(process.cwd(),file),before:hash(readFileSync(file,"utf8")),after:hash(text),bytes:Buffer.byteLength(text)})),prototype=dirname(app);
await standaloneReleaseCommand({app,html:join(prototype,"index.html"),build:join(prototype,"build.ts"),updates,scope:"ifc-depth-inspection",plan,planFile:"ifc-standalone-r9995-plan.json"});
