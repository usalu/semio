import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { defineConfig } from "vitest/config";

const digest=bytes=>createHash("sha256").update(bytes).digest("hex");
const receipt=readFileSync(new URL("./🗑️generated/bim-shell-sync-live-0650.json",import.meta.url));
if(digest(receipt)!=="57900411eee3aeab363f6bb1f65d5fed66cb1a6763c84bd61fbd68498b90c3c4")throw Error("ShellHost test has an unexpected source receipt");
const rows=JSON.parse(receipt.toString("utf8"));

function instrument(source, id){
 const row=rows.find(item=>id.replaceAll("\\","/").endsWith("/"+item.path));
 if(!row)return;
 if(digest(source)!==row.after)throw Error("ShellHost test input changed: "+row.path);
 const observations=new Map([
  ["🧩️shell-core-state/🟦️.ts", ["  core.shellStateRef = shellStore.ref;", "  (globalThis as any).__bimTestShellStore = shellStore;"]],
  ["🔸️canvas/🟦️.tsx", ["  const statuses = shellState.sync.syncStatusByDocumentId;", "  (globalThis as any).__bimTestRenderState = shellState;"]],
 ]);
 for(const [suffix,[anchor,observation]]of observations)if(row.path.endsWith(suffix)){
  if(source.split(anchor).length!==2)throw Error("Missing unique ShellHost observation: "+row.path);
  return source.replace(anchor,anchor+"\n"+observation);
 }
}

export default defineConfig({
 plugins:[{name:"observe-reviewed-live-shell",enforce:"pre",transform:instrument}],
 test:{include:[
  ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/bim-shell-sync-store.test.tsx",
  ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️26/GET-BIM-PLUGIN-WORKING-END-TO-END/bim-shell-sync-integration.test.tsx",
 ],environment:"jsdom",maxWorkers:1},
});
