import { join } from "node:path";
const root=process.cwd(), os=join(root,"🧰️framework/🛍️products/💻️os/🔨️modules"), activation=join(os,"🧑‍💻dev/♻️activation"), plugin=join(os,"🔌️plugin");
const entrypoints=[join(import.meta.dir,"await-managed-sourcing.ts"),...["🟦️.ts","🔍️freshness/🟦️.ts","🔖️identity/🟦️.ts","🪪️instance/🟦️.ts"].map(x=>join(activation,x)),...["📇️registry/📦️deployment/🟦️.ts","📇️registry/📖️catalog-view/🟦️.ts"].map(x=>join(plugin,x)),join(root,"🧰️framework/🔨️modules/🏃️process/🪪️agent-sessions/🧭️ancestry/🟦️.ts"),join(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts")];
const result=await Bun.build({entrypoints,target:"bun",write:false,throw:false});
console.log(JSON.stringify({success:result.success,errors:result.logs.map(x=>({message:x.message,position:x.position,level:x.level}))},null,2));
