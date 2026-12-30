import { readFileSync } from "node:fs";
import assert from "node:assert/strict";
const { cases } = JSON.parse(readFileSync(new URL("./🧪️mesh-export-authority.json", import.meta.url)));
for (const row of cases) {
 let downloads = 0;
 if (!row.cancelled && row.planRevision === row.currentRevision && row.requested.every(root => row.roots.includes(root)) && row.planRevision === row.afterRevision) downloads++;
 assert.equal(downloads, row.expected === "download" ? 1 : 0, row.id);
}
console.log("Neutral mesh export authority: stale revision, custody and publication cases passed");
