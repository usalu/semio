import {readFileSync} from "node:fs";
import {literalUrlReads} from "./url-token-candidate.ts";

for(const path of ["🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🚒️edit-health/🔌️adapters/🟦️.ts","🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🗓️scheduler/💾️store/🟦️.ts"]){
 const text=readFileSync(path,"utf8");try{literalUrlReads(text);console.log(path,"ok");}catch(error){const message=String((error as Error).message),match=/at (\d+)$/u.exec(message),at=Number(match?.[1]??0),chars=[...text];console.log(path,message,JSON.stringify(chars.slice(Math.max(0,at-100),at+100).join("")));}
}
