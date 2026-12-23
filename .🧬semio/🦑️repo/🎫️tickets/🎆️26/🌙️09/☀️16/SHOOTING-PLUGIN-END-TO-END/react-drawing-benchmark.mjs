/** ⏱️ Times the React drawing exporter in Chromium: `[--profile] [--triangles=100000] [--repeats=3] [sphere|boxes|pins ...] [flat|shaded]`. The first repeat runs on a cold page. */
import { join } from "node:path";
import { loadPlaywrightV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧰️tools/🟦️.ts";
import { findWorkspaceRoot } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🧭️routing/🟦️.ts";
import { browserLaunchOptionsV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🧪️testing/🌐️browser/🟦️.ts";

const options = process.argv.slice(2);
const option = (name, fallback) => Number(options.find((value) => value.startsWith(`--${name}=`))?.split("=")[1] ?? fallback);
const profiled = options.includes("--profile"), triangles = option("triangles", 100_000), repeats = option("repeats", 3);
const chosen = (values) => { const some = values.filter((value) => options.includes(value)); return some.length ? some : values; };
const built = await Bun.build({ entrypoints: [join(import.meta.dir, "react-drawing-benchmark-entry.ts")], target: "browser", minify: !profiled, define: { "process.env.NODE_ENV": JSON.stringify("production") } });
if (!built.success) throw new AggregateError(built.logs, "build benchmark");
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch: (request) => new URL(request.url).pathname === "/entry.js" ? new Response(built.outputs[0], { headers: { "content-type": "text/javascript" } }) : new Response("<!doctype html><meta charset=utf-8>", { headers: { "content-type": "text/html" } }) });
let browser;
try {
  const { chromium } = await loadPlaywrightV1(findWorkspaceRoot());
  browser = await chromium.launch({ ...browserLaunchOptionsV1(), channel: "chromium" });
  for (const kind of chosen(["sphere", "boxes", "pins"])) {
    for (const style of chosen(["flat", "shaded"])) {
      const page = await browser.newPage();
      await page.goto(server.url.href);
      await page.waitForTimeout(option("settle", 1500));
      const session = profiled && await page.context().newCDPSession(page);
      if (session) {
        await session.send("Profiler.enable");
        await session.send("Profiler.setSamplingInterval", { interval: 500 });
        await session.send("Profiler.start");
      }
      console.log(JSON.stringify(await page.evaluate(async (input) => (await import("/entry.js")).measure(...input), [kind, triangles, style, repeats])));
      if (session) {
        const { profile } = await session.send("Profiler.stop");
        const self = new Map(), names = new Map(profile.nodes.map((node) => [node.id, `${node.callFrame.functionName || "?"}:${node.callFrame.lineNumber}`]));
        for (const [index, id] of profile.samples.entries()) self.set(names.get(id), (self.get(names.get(id)) ?? 0) + profile.timeDeltas[index] / 1000);
        const idle = new Set(["(program):-1", "(idle):-1", "(garbage collector):-1"]), runs = [];
        for (let at = 0, spent = 0, from = 0; at < profile.samples.length; at++) {
          if (!idle.has(names.get(profile.samples[at]))) [spent, from] = [0, at];
          else runs.push([(spent += profile.timeDeltas[at] / 1000), from, at]);
        }
        const longest = new Map(runs.map(([spent, from, at]) => [from, [spent, at]]));
        for (const [from, [spent, at]] of [...longest].sort((a, b) => b[1][0] - a[1][0]).slice(0, 4)) console.log(`no script for ${spent.toFixed(0)} ms: ${names.get(profile.samples[from])} -> ${names.get(profile.samples[at + 1])}`);
        const parents = new Map(profile.nodes.flatMap((node) => (node.children ?? []).map((child) => [child, node.id]))), stages = new Map();
        for (const [index, id] of profile.samples.entries()) {
          let stage = id;
          while (parents.has(stage) && names.get(parents.get(stage)) !== "(root):-1") stage = parents.get(stage);
          stages.set(names.get(stage), (stages.get(names.get(stage)) ?? 0) + profile.timeDeltas[index] / 1000);
        }
        for (const [name, spent] of [...stages].sort((a, b) => b[1] - a[1]).slice(0, 14)) console.log(`${spent.toFixed(0).padStart(7)} ms in stage ${name}`);
        for (const [name, spent] of [...self].sort((a, b) => b[1] - a[1]).slice(0, 32)) console.log(`${spent.toFixed(0).padStart(7)} ms  ${name}`);
      }
      await page.close();
    }
  }
} finally {
  await browser?.close();
  await server.stop(true);
}
