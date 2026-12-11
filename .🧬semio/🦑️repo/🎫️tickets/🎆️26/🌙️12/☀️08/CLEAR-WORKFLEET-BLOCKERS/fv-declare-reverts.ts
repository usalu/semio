import {randomBytes} from "node:crypto";
import {readFileSync} from "node:fs";
import {writeDeleteIntentV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧯️delete-breaker/🗑️ledger/🟦️.ts";
const paths=JSON.parse(readFileSync(new URL("./🗑️generated/fv/revert-set.json",import.meta.url),"utf8")) as string[],now=Date.now();
for(const prefix of paths)await writeDeleteIntentV1("/Users/Shared/semio-store",{version:1,id:`${now.toString(36)}-${randomBytes(3).toString("hex")}`,origin:"g1-server",prefix,maximum:1,wallMs:now,untilMs:now+120*60_000,reason:"restore the owner content a bad restore of lane FV replaced",agent:"claude-fv",kind:"revert"});
console.log(paths.length);
