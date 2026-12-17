import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import equal from "lodash/isEqual.js";
const root=dirname(fileURLToPath(import.meta.url));const f=await Bun.file(join(root,"native-archive-pair-law.json")).json();if(!equal(f.cases,["paired","foreign","reversed","duplicate","missing","descriptor"]))throw Error("pair law");const c=Bun.spawn(["repo","tools","exec","--light","python","--",join(root,"test-native-archive-pair.py")],{env:{...process.env,ARCHIVE_PAIR_LAW:f.cases.join(",")},stdout:"inherit",stderr:"inherit"});process.exit(await c.exited);
