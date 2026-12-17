import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import equal from "lodash/isEqual.js";
const root=dirname(fileURLToPath(import.meta.url));let f=await Bun.file(join(root,"pack-bound-schema-law.json")).json();if(!equal(Object.values(f),["complete","refuse","refuse","refuse"]))throw Error("bound source fixture");const c=Bun.spawn(["repo","tools","exec","--light","python","--",join(root,"test-pack-bound-schema.py")],{env:{...process.env,PACK_BOUND_LAW:Object.values(f).join(",")},stdout:"inherit",stderr:"inherit"});process.exit(await c.exited);
