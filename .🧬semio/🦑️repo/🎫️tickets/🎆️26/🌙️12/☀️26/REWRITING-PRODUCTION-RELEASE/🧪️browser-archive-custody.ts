import { resolve, join } from "node:path";
import { mkdir, mkdtemp, rm, rmdir } from "node:fs/promises";
import { equal, ok } from "node:assert/strict";
import { fileURLToPath } from "node:url";

declare global {
  interface Window {
    lane: ReturnType<typeof import("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🛤️archive-lane/🟦️.ts").browserArchiveLaneV1>;
    writer: Awaited<ReturnType<Window["lane"]["claim"]>>;
    changes: number;
  }
}

process.env.PLAYWRIGHT_BROWSERS_PATH ??= resolve(".🧬semio/🦑️repo/⚡️cache/tools/ms-playwright");
const { chromium, firefox, webkit } = await import("playwright");

const entry = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🌐️browser-store/🛤️archive-lane/🟦️.ts";
const bundle = await Bun.build({ entrypoints: [entry], target: "browser", format: "esm", minify: true });
if (!bundle.success) throw new AggregateError(bundle.logs, "Browser archive bundle did not link");
const html = '<!doctype html><meta charset="utf-8"><script type="module">import { browserArchiveLaneV1 } from "/lane.js";window.lane=browserArchiveLaneV1();</script>';
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
  return new URL(request.url).pathname === "/lane.js" ? new Response(bundle.outputs[0], { headers: { "content-type": "text/javascript" } }) : new Response(html, { headers: { "content-type": "text/html" } });
} });

const generated = fileURLToPath(new URL("./🗑️generated", import.meta.url));
await mkdir(generated, { recursive: true });
const scratch = await mkdtemp(join(generated, "archive-"));
const failures: unknown[] = [];
try {
  const selected = new Set(process.argv.slice(2));
  for (const [name, launcher] of Object.entries({ chromium, firefox, webkit })) {
    if (selected.size > 0 && !selected.has(name)) continue;
    const profile = join(scratch, name);
    await mkdir(profile);
    let context: Awaited<ReturnType<typeof launcher.launchPersistentContext>> | undefined;
    try {
      context = await launcher.launchPersistentContext(profile, { headless: true, downloadsPath: scratch });
      const writer = await context.newPage();
      const reader = await context.newPage();
      for (const page of [writer, reader]) {
        await page.goto(server.url.href);
        await page.waitForFunction(() => Boolean(window.lane));
      }
      const claim = () => async () => {
        window.writer = await window.lane.claim("rewrite-test");
        return window.writer?.epoch ?? null;
      };
      const save = ({ epoch, byte }: { epoch: number; byte: number }) => window.lane.request("rewrite-test", { method: "PUT", schema: "rewriting", body: Uint8Array.of(1, 1, byte, 0, 0), epoch, references: [] }).then(response => response.status);
      const read = async () => new Uint8Array(await (await window.lane.request("rewrite-test")).arrayBuffer())[2];
      const first = await writer.evaluate(claim());
      ok(first);
      equal(await reader.evaluate(claim()), null);
      await reader.evaluate(() => {
        window.changes = 0;
        window.lane.watch("rewrite-test", () => { window.changes++; }, new AbortController().signal);
      });
      equal(await writer.evaluate(save, { epoch: first, byte: 7 }), 200);
      await reader.waitForFunction(() => window.changes === 1);
      equal(await reader.evaluate(read), 7);
      await writer.close();
      let second: number | null = null;
      const deadline = Date.now() + 5_000;
      while (second === null && Date.now() < deadline) {
        second = await reader.evaluate(claim());
        if (second === null) await Bun.sleep(25);
      }
      ok(second && second > first);
      equal(await reader.evaluate(save, { epoch: first, byte: 8 }), 409);
      equal(await reader.evaluate(save, { epoch: second, byte: 9 }), 200);
      equal(await reader.evaluate(epoch => window.lane.identify("rewrite-test", epoch, { pluginId: "trinity", appId: "rewriting", documentId: "river", name: "River" }).then(response => response.status), second), 200);
      await reader.reload();
      await reader.waitForFunction(() => Boolean(window.lane));
      equal(await reader.evaluate(read), 9);
      equal(await reader.evaluate(async () => (await window.lane.catalog()).find(row => row.key === "rewrite-test")?.identity?.name), "River");
      let third: number | null = null;
      const reopenedBy = Date.now() + 5_000;
      while (third === null && Date.now() < reopenedBy) {
        third = await reader.evaluate(claim());
        if (third === null) await Bun.sleep(25);
      }
      ok(third && third > second);
      const remove = (epoch: number) => window.lane.remove("rewrite-test", epoch).then(response => response.status);
      equal(await reader.evaluate(remove, second), 409);
      equal(await reader.evaluate(remove, third), 200);
      await reader.reload();
      await reader.waitForFunction(() => Boolean(window.lane));
      equal(await reader.evaluate(async () => (await window.lane.request("rewrite-test")).status), 204);
      equal(await reader.evaluate(async () => (await window.lane.catalog()).length), 0);
      console.log(JSON.stringify({ browser: name, firstEpoch: first, secondEpoch: second, removedWith: third, retainedBeforeDeletion: 9 }));
    } catch (error) { failures.push(error); }
    finally { await context?.close(); }
  }
} finally {
  server.stop(true);
  await rm(scratch, { recursive: true, force: true });
  await rmdir(generated).catch(() => undefined);
}
if (failures.length) throw new AggregateError(failures, "Browser archive verification failed");
