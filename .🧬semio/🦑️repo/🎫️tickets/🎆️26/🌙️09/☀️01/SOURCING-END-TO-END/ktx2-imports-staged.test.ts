import {test,expect,mock} from "bun:test";
import {resolve,dirname} from "node:path";
import {pathToFileURL} from "node:url";
import {staged} from "./ktx2-batch-syntax.test.ts";
import {m} from "./ktx2-mounted-staged.test.ts";
const entry=Object.entries(staged).find(([path])=>path.endsWith("🌐️World3dHost/🧩️glb-surface/🟦️.tsx"))!;mock.module(resolve(entry[0]),()=>m);
const suffixes=["🌐️World3dHost/🟦️.tsx","🌐️World3dHost/🛤️tool-run-trace-lane/🟦️.tsx","🌐️World3dHost/🗂️catalogue-drop/🟦️.tsx","🌐️World3dHost/🧱️instance-layers/🧊️instance-node/🟦️.tsx"];
test("four staged GLB consumers resolve their real import graph",async()=>{expect(m.WorldGlbAsset).toBeFunction();for(const suffix of suffixes){const [path,source]=Object.entries(staged).find(([p])=>p.endsWith(suffix))!;const dir=dirname(resolve(path));const absolute=source.replace(/(from\s+["'])(\.[^"']+)(["'])/g,(_all,prefix,value,end)=>prefix+pathToFileURL(resolve(dir,value)).href+end);const js=new Bun.Transpiler({loader:"tsx"}).transformSync(absolute);const result=await import("data:text/javascript;base64,"+Buffer.from(js).toString("base64"));expect(Object.keys(result).length).toBeGreaterThan(0);}});
