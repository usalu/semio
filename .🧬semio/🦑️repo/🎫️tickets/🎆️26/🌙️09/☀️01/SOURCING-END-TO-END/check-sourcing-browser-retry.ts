import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {prepareServeLeaseCheckerV1} from "./serve-lease-checker-loader.ts";

const generated=join(import.meta.dir,"🗑️generated");
const readinessDir=process.env.SOURCING_BROWSER_ATTEMPT_DIR ?? generated;
const source=await readFile(join(generated,"check-sourcing-dev-browser.ts"),"utf8");
const code=prepareServeLeaseCheckerV1(source,readinessDir,join(import.meta.dir,"serve-lease-retry.ts"),process.env.SOURCING_ACCEPTANCE_CUT);
const compiled=new Bun.Transpiler({loader:"ts",target:"bun"}).transformSync(code);
await import("data:text/javascript;base64,"+Buffer.from(compiled).toString("base64"));
