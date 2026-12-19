import {offloadFleetGrantFactsV1} from "./🟦️.ts";

/** 🏁️ The verb the native `repo cargo` ingress runs once before its grant is sized (`<bun> entry.ts`): answers the fleet facts as one JSON object on the standard output, always exit status 0 (`{}` keeps the local grant). */
process.stdout.write(JSON.stringify(await offloadFleetGrantFactsV1(process.env))+"\n");
