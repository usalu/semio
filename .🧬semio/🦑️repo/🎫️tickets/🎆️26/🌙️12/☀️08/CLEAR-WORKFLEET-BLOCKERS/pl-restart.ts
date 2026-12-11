import {randomBytes} from "node:crypto";
import {writeRestartV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🟦️.ts";
const [,, origin, reason="adopt the admission backoff"]=process.argv;
if(origin===undefined)throw Error("usage: bun pl-restart.ts <origin> [reason]");
await writeRestartV1("/Users/Shared/semio-store",{version:1,originId:origin,by:"g1-server",nonce:randomBytes(8).toString("hex"),wallMs:Date.now(),reason});
console.log("restart ordered for",origin);
