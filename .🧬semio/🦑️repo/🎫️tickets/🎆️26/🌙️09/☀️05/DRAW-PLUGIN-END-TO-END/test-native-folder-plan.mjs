import {dirname,join} from "node:path";
import {fileURLToPath} from "node:url";
import equal from "lodash/isEqual.js";
const root=dirname(fileURLToPath(import.meta.url));const f=await Bun.file(join(root,"native-folder-plan-law.json")).json();if(!equal(f.invalid,["0","9007199254740992","4611686018427387904","9223372036854775808","18446744073709551615"]))throw Error("operation law");const c=Bun.spawn(["repo","tools","exec","--light","python","--",join(root,"test-native-folder-plan.py")],{env:{...process.env,FOLDER_PLAN_LAW:join(root,"native-folder-plan-law.json")},stdout:"inherit",stderr:"inherit"});process.exit(await c.exited);
