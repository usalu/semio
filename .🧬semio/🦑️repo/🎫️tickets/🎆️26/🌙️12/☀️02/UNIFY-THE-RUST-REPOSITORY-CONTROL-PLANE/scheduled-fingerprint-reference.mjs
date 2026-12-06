/** 🧮 Evaluate the retained scheduler fingerprint and complete key. */
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {pathToFileURL} from "node:url";
const W=process.cwd(),input=JSON.parse(readFileSync(process.argv[2],"utf8"));
const owner=await import(pathToFileURL(resolve(W,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧭️invocation/🗓️schedule/🟦️.ts")).href);
const scheduler=await import(pathToFileURL(resolve(W,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/🟦️.ts")).href);
const p=input.limit===undefined?scheduler.SCHEDULER_POLICY_V1:{...scheduler.SCHEDULER_POLICY_V1,fingerprintEntries:input.limit};
const fingerprint=owner.commandFingerprintV1(input.root,p);console.log(JSON.stringify({fingerprint,key:owner.scheduledKeyV1(input.args,fingerprint)}));
