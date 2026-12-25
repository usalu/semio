/** 🧾️ Every command of the published XLSX editor, run through the command panel in one browser session: effect, notices, time, undo, redo, console errors and,
 * once per group, the saved file with openpyxl; then typing, history, clipboard, fill, view, large workbooks and the German pass.
 * Usage: `command-audit.ts <out> <group>...` against the site served on 127.0.0.1:6292. Appends one JSON line per step to `<out>/results-r2.jsonl`.
 * @see ./command-audit-kit.ts
 * @see ../command-audit-1224.md */
import { appendFileSync, mkdirSync, statSync } from "node:fs";
import { inBrowser, target } from "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END/xlsx-user-grid.ts";
import { audit } from "./command-audit-kit.ts";
import { groups as commands } from "./command-audit-cases.ts";
import { extraGroups } from "./command-audit-extras.ts";
import { probes } from "./command-audit-probe.ts";

const groups = { ...commands, ...extraGroups, ...probes };
const [out, ...wanted] = process.argv.slice(2) as [string, ...string[]];
mkdirSync(out, { recursive: true });
appendFileSync(`${out}/results-r2.jsonl`, `${JSON.stringify({ group: wanted.join("+"), id: "build", name: "build", published: statSync("/Users/ueli/.l/3f08/xlsx-work/site-2/pages/index.html").mtime.toISOString() })}\n`);
target.url = "http://127.0.0.1:6292/";

for (const locale of ["en", "de"] as const) {
  const names = wanted.filter((name) => (locale === "de") === name.startsWith("german"));
  if (!names.length) continue;
  for (const name of names) {
    await inBrowser(async (j) => {
      await j.page.context().route("https://example.com/**", (route) => route.fulfill({ status: 200, contentType: "text/html", body: "<title>link</title>" }));
      const a = audit(j, out, name);
      const started = performance.now();
      try {
        const group = groups[name]!;
        await j.open(group.book(), `Audit-${name}-${Date.now() % 100000}.xlsx`, group.sheet, group.first);
        a.write({ id: "open", name: `open ${name}`, ms: Math.round(performance.now() - started), ...(await a.memory()) });
        await j.shot(`opened-${name}`);
        await group.run(a);
      } catch (error) {
        a.write({ id: "group", name: `group ${name}`, error: String(error).slice(0, 600) });
        await j.shot(`group-${name}`);
      }
      a.write({ id: "memory", name: `end ${name}`, seconds: Math.round((performance.now() - started) / 1000), ...(await a.memory().catch(() => ({}))) });
    })(locale, name, `${out}/shots-${name}`).catch((error) => {
      appendFileSync(`${out}/results-r2.jsonl`, `${JSON.stringify({ group: name, id: "session", error: String(error).slice(0, 600) })}\n`);
      console.log(`SESSION ${String(error).slice(0, 600)}`);
    });
  }
}
process.exit(0);
