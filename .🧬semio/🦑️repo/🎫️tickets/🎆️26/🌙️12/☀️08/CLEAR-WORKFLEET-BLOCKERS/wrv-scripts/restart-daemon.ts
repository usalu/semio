import {randomBytes} from "node:crypto";
import {writeRestartV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🩺️attest/🟦️.ts";
const origin=process.argv[2];
if(origin===undefined)throw new Error("origin required");
await writeRestartV1("/Users/Shared/semio-store",{version:1,originId:origin,by:"wrv",nonce:randomBytes(8).toString("hex"),wallMs:Date.now(),reason:"WRV: leave the frozen old native daemon (code 5b809c52) and adopt the pinned sealed code; its cursors sit in compacted segments and it applies nothing"});
console.log("restart directive written for",origin);
