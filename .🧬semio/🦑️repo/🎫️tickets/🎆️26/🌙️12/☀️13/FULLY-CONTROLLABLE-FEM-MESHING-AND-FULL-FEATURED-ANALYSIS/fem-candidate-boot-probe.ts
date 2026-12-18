import { createRequire } from "node:module";
import { mkdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const [dimension, address] = process.argv.slice(2);
if ((dimension !== "2d" && dimension !== "3d") || !address) throw Error("Pass dimension and origin");
const url = new URL(address);
if (url.hostname !== "127.0.0.1" || url.protocol !== "http:") throw Error("Use a local origin");
const matrix = join(resolve(import.meta.dir, "../../../../../../.."), ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-FEM-PLUGIN-WORKING-END-TO-END/matrix-v3");
const { chromium } = createRequire(join(matrix, "package.json"))("playwright");
const { APPS } = await import(join(matrix, "apps.mjs"));
const { Ctx } = await import(join(matrix, "lib.mjs"));
const { activateGuestTrace, writeGuestTrace } = await import(join(matrix, "guest-trace.mjs"));
const out = join(import.meta.dir, "🗑️generated", "candidate-boot-" + dimension + "-" + url.port);
mkdirSync(out, { recursive: true });
const browser = await chromium.launch();
const ctx = new Ctx({ ...APPS[dimension], url: url.href }, browser, { out, shots: join(out, "shots") });
const messages: unknown[] = [];
try {
  await ctx.init();
  if (process.env.FEM_GUEST_TRACE === "1") await activateGuestTrace(ctx.page);
  ctx.page.on("pageerror", error => messages.push({ kind: "pageerror", stack: error.stack }));
  ctx.page.on("console", async message => {
    if (message.type() !== "error") return;
    const values = await Promise.all(message.args().map(value => value.evaluate(item => item instanceof Error ? item.stack : String(item)).catch(() => undefined)));
    messages.push({ kind: "console", text: message.text(), location: message.location(), values });
  });
  await ctx.boot(60_000);
  writeFileSync(join(out, "report.json"), JSON.stringify({ pass: true, dimension, messages, caption: await ctx.caption() }, null, 2));
  console.log("PASS " + dimension + " candidate boot");
} catch (error) {
  writeFileSync(join(out, "report.json"), JSON.stringify({ pass: false, dimension, messages, error: String(error) }, null, 2));
  if (process.env.FEM_GUEST_TRACE === "1") await writeGuestTrace(ctx.page, join(out, "guest-trace.json")).catch(() => undefined);
  await ctx.shot("candidate-boot-failure").catch(() => undefined);
  throw error;
} finally {
  await browser.close();
}
