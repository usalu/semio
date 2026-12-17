import {dirname,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import equal from "lodash/isEqual.js";
const root=dirname(fileURLToPath(import.meta.url));const path=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🛬️decode/🗂️file/🧪️tests/🧫️fixtures/🔣️.json");const f=await Bun.file(path).json();const kinds=f.records.map(x=>x.kind);if(!equal(kinds,[3,1,4,4,65,69,126]))throw Error(`unexpected SPR fixture kinds ${kinds}`);const c=Bun.spawn(["repo","tools","exec","--light","python","--",join(root,"test-history-bound-frames.py")],{env:{...process.env,SPR_LAW:path,SPR_EXPECTED_KINDS:kinds.join(",")},stdout:"inherit",stderr:"inherit"});process.exit(await c.exited);
