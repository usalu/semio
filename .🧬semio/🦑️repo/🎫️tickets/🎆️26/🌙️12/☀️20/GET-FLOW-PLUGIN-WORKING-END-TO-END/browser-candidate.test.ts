import { expect, test } from "bun:test";
import { mkdir, mkdtemp, rm } from "node:fs/promises";
import { join } from "node:path";
import fixture from "./browser-candidate.json" with { type: "json" };

const script = join(import.meta.dir, "flow-acceptance.ts");

async function invoke(options: readonly string[]) {
  const child = Bun.spawn([process.execPath, script, ...options], { stdout: "pipe", stderr: "pipe" });
  const [exit, stderr] = await Promise.all([child.exited, new Response(child.stderr).text()]);
  return { exit, stderr, errors: stderr.split("\n").filter(line => line.startsWith("error: ")) };
}

test("browser smoke requires a separate complete candidate invocation", async () => {
  for (const { arguments: options, error } of fixture.rejections) {
    const actual = await invoke(options);
    expect(actual.exit).toBe(1);
    expect(actual.errors).toEqual(["error: " + error]);
  }
}, 15_000);

test("each authorized engine checks the release receipt before launching", async () => {
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const emptyCandidate = await mkdtemp(join(generated, "browser-smoke-empty-"));
  try {
    for (const engine of fixture.engines) {
      const actual = await invoke(["--smoke-candidate=" + emptyCandidate, "--browser-engine=" + engine]);
      expect(actual.exit).toBe(1);
      expect(actual.stderr).toMatch(/^ENOENT:/m);
      expect(actual.stderr).toContain(join(emptyCandidate, ".semio-site.json"));
    }
  } finally { await rm(emptyCandidate, { recursive: true }); }
}, 15_000);
