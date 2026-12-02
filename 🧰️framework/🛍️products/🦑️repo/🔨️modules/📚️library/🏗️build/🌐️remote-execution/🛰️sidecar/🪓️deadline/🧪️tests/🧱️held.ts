import {writeSync} from "node:fs";
import {startSidecarDeadlineV1} from "../🟦️.ts";

const deadline=startSidecarDeadlineV1();
await Bun.sleep(300);
deadline.arm(Number(process.argv[2]));
writeSync(1,"armed\n");
for(;;){}
