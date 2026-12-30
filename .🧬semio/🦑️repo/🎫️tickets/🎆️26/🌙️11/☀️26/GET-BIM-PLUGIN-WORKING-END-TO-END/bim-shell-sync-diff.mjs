import { readFile, writeFile } from "node:fs/promises";
import { resolve } from "node:path";
import { shellSyncInputsV1, transformShellSyncV1 } from "./bim-shell-sync-transform.mjs";

const prefix = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements";

/** 🧾 Produces zero-context unified hunks without copying source files into the ticket. */
function hunks(before, after) {
  const a = before.split("\n"), b = after.split("\n");
  if (a.at(-1) === "") a.pop();
  if (b.at(-1) === "") b.pop();
  const width = b.length + 1, dp = new Uint32Array((a.length + 1) * width);
  for (let i = a.length - 1; i >= 0; i--) for (let j = b.length - 1; j >= 0; j--) dp[i * width + j] = a[i] === b[j] ? 1 + dp[(i + 1) * width + j + 1] : Math.max(dp[(i + 1) * width + j], dp[i * width + j + 1]);
  let i = 0, j = 0, out = "";
  while (i < a.length || j < b.length) {
    if (i < a.length && j < b.length && a[i] === b[j]) { i++; j++; continue; }
    const old = i, next = j, rows = [];
    while ((i < a.length || j < b.length) && !(i < a.length && j < b.length && a[i] === b[j])) {
      if (i < a.length && (j === b.length || dp[(i + 1) * width + j] >= dp[i * width + j + 1])) rows.push("-" + a[i++]);
      else rows.push("+" + b[j++]);
    }
    const removed = i - old, added = j - next;
    out += `@@ -${removed ? old + 1 : old},${removed} +${added ? next + 1 : next},${added} @@\n${rows.join("\n")}\n`;
  }
  return out;
}

let patch = "";
for (const { path } of shellSyncInputsV1) {
  const relative = prefix + path, absolute = resolve(relative), before = await readFile(absolute, "utf8");
  const after = transformShellSyncV1(before, absolute);
  patch += `--- a/${relative}\n+++ b/${relative}\n${hunks(before, after)}`;
}
await writeFile(new URL("./bim-shell-sync-integration.patch", import.meta.url), patch);
