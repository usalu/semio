import {writeFile} from "node:fs/promises";
import {join} from "node:path";
import {runLedgerCollectorV1} from "../🔌️real/🟦️.ts";

const root=process.env.SEMIO_WORKSPACE_ROOT!;
await runLedgerCollectorV1(root,process.env,undefined,undefined,"dependencies",{},[join(root,"unexpected-nested-collector")]);
await writeFile(join(root,"finished.json"),JSON.stringify({arguments:process.argv.slice(2),child:process.env.SEMIO_DISK_RECOVERY_CHILD}));
