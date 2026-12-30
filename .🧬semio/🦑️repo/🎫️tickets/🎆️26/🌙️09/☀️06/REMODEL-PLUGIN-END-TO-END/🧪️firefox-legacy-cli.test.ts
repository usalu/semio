import { expect, test } from "bun:test";
import { mkdtemp, readFile, rm } from "node:fs/promises";
import { join } from "node:path";

test("historical Firefox BiDi smoke CLI retains its four positional arguments", async () => {
  const output = await mkdtemp(join(import.meta.dir, "🗑️generated/fb-"));
  const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch: () => new Response("<!doctype html><title>Fixture</title><body data-semio-os-ready>ready</body>", { headers: { "content-type": "text/html" } }) });
  try {
    const child = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", join(import.meta.dir, "🧪️firefox-smoke.mjs"), "/Applications/Firefox.app/Contents/MacOS/firefox", server.url.href, output, "0"], { stdout: "pipe", stderr: "pipe" });
    const [exit, stdout, stderr] = await Promise.all([child.exited, new Response(child.stdout).text(), new Response(child.stderr).text()]);
    expect({ exit, stdout, stderr }).toMatchObject({ exit: 0 });
    const report = JSON.parse(await readFile(join(output, "report.json"), "utf8"));
    expect(report.passed).toBe(true);
    expect(report.page.ready).toBe(true);
    expect(report.core).toBeUndefined();
  } finally { await server.stop(true); await rm(output, { recursive: true, force: true }); }
}, 45000);
