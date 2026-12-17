import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
const root=dirname(fileURLToPath(import.meta.url));const f=await Bun.file(join(root,"hub-draw-root-fixture.json")).json();
if(f.size!==f.width*f.height*4||f.pages!==Math.ceil(f.size/65480)||f.rootByte!==171)throw Error("neutral raster fixture");
const child=Bun.spawn(["repo","tools","exec","--light","python","--",join(root,"test-hub-draw-root-visit.py")],{env:{...process.env,HUB_DRAW_ROOT_LAW:`${f.rootByte}:${f.size}:${f.pages}`},stdout:"inherit",stderr:"inherit"});process.exit(await child.exited);
