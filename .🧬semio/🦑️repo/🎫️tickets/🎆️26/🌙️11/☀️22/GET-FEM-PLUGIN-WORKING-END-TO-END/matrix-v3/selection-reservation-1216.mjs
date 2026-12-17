import { mkdir, writeFile } from "node:fs/promises";
import { chromium } from "playwright";
import { APPS } from "./apps.mjs";
import { Ctx } from "./lib.mjs";

const [url, expected, runName] = process.argv.slice(2);
if (!/^[\da-f]{64}$/.test(expected ?? "") || !/^[\w-]+$/.test(runName ?? "")) throw Error("Provide the stage digest and run name");
const endpoint = new URL("/🔌️plugin-modules/🏗️fem/🧾️receipt.json", url);
const digest = async () => (await (await fetch(endpoint)).json()).wasmSha256;
if (await digest() !== expected) throw Error("Unexpected component digest");
const out = "../🗑️generated/" + runName;
await mkdir(out, { recursive: true });
const browser = await chromium.launch({ headless: true });
try {
  const x = new Ctx({ ...APPS["2d"], url }, browser, { out, shots: out + "/shots" });
  const names = [x.app.nodeA.re, x.app.nodeB.re];
  await x.init();
  await x.boot(180000);
  const mark = x.mark();
  const picks = [];
  let previous = null;
  for (let index = 0; index < 70; index++) {
    const picked = await x.selectRow(names[index % names.length], { group: "Nodes" });
    const row = { accepted: picked.ok, selection: picked.sel?.id ?? null, why: picked.why };
    picks.push(row);
    if (!row.accepted || row.selection === null || row.selection === previous) break;
    previous = row.selection;
    if ((index + 1) % 10 === 0) console.log(`Verified ${index + 1} alternating selections`);
  }
  const con = x.consoleSince(mark);
  const actual = await digest();
  const complete = picks.length === 70 && picks.every(({ accepted, selection }) => accepted && selection !== null)
    && picks.every(({ selection }, index) => index === 0 || selection !== picks[index - 1].selection);
  const result = { expected, actual, picks, console: con, complete };
  await writeFile(out + "/results.json", JSON.stringify(result, null, 2));
  console.log(JSON.stringify({ complete, verified: picks.filter(({ accepted }) => accepted).length, last: picks.at(-1), fatal: con.fatal }));
  if (!complete || con.fatal > 0 || actual !== expected) process.exitCode = 1;
} finally {
  await browser.close();
}
