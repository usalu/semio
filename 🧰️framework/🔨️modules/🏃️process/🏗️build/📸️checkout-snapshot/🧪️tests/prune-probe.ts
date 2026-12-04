import {pruneCheckoutSnapshotsV1} from "../🟦️.ts";

const [workspace,state]=process.argv.slice(2);
if(!workspace||!state)throw Error("Private checkout and state required");
const removed=await pruneCheckoutSnapshotsV1({workspace,state,retained:0,minimumFreeBytes:0});
process.stdout.write(JSON.stringify(removed));
