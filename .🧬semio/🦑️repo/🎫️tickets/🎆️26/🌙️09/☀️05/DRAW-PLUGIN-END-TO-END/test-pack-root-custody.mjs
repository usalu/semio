import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import equal from "lodash/isEqual.js";
const root=dirname(fileURLToPath(import.meta.url));let f=await Bun.file(join(root,"pack-root-custody-law.json")).json();if(!equal(Object.values(f),["hidden","hidden","visible","hidden"]))throw Error("custody fixture");const c=Bun.spawn(["repo","tools","exec","--light","python","--",join(root,"test-pack-root-custody.py")],{env:{...process.env,ROOT_CUSTODY_LAW:Object.values(f).join(",")},stdout:"inherit",stderr:"inherit"});process.exit(await c.exited);
