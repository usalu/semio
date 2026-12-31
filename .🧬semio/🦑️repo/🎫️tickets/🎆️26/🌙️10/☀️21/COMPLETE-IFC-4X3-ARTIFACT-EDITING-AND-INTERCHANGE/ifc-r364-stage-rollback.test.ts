/** 🛟 Checks that a refused Pages refresh restores the previous owned release. */
import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import { cp, mkdir, mkdtemp, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { readPinnedStandaloneIfcSite } from "./ifc-pinned-standalone-site.ts";

const cache = join(import.meta.dirname, "🗑️generated");
const installedPin = "8d58854687d745134bce67aac6680e7689d597c27bebbd0f34ed6b44e7de344e";
const candidatePin = "47a9e5e5a024f8da8f7033bedcec0848c548d071748c8ec91735532b65c9bb96";
const hash = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");

test("a conflicting unowned asset rolls Pages back, then the exact candidate stages on retry", async () => {
  const run = await mkdtemp(join(cache, "pgr-"));
  const checkout = join(run, "old"), candidate = join(run, "new");
  const installed = join(cache, "r359-auth"), incoming = join(cache, "r364-auth");
  await readPinnedStandaloneIfcSite(installed, installedPin);
  await readPinnedStandaloneIfcSite(incoming, candidatePin);
  try {
    await cp(installed, checkout, { recursive: true, verbatimSymlinks: true });
    await mkdir(join(checkout, ".git"));
    await writeFile(join(checkout, "README.md"), "owner notes");
    await mkdir(candidate);
    for (const [file, bytes] of await readPinnedStandaloneIfcSite(incoming, candidatePin)) {
      await writeFile(join(candidate, file), bytes);
    }
    const originalNames = await readdir(checkout);
    const extras = "edition-worker-preview.txt";
    await writeFile(join(candidate, extras), "incoming candidate");
    await writeFile(join(checkout, extras), "owner asset");
    const rows = await Promise.all((await readdir(candidate)).sort().map(async path => {
      const bytes = await readFile(join(candidate, path));
      return { path, bytes: bytes.length, sha256: hash(bytes) };
    }));
    const collisionPin = hash(JSON.stringify({ version: 1, build: "ifc-proof-of-concept", files: rows }, null, 2) + "\n");
    const stage = async (pin: string) => {
      const child = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--",
        join(import.meta.dirname, "ifc-poc-stage.ts"), candidate, checkout, installedPin, pin], {
        stdout: "pipe", stderr: "pipe",
      });
      const [code, output, error] = await Promise.all([
        child.exited, new Response(child.stdout).text(), new Response(child.stderr).text(),
      ]);
      return { code, output, error };
    };
    const refusal = await stage(collisionPin);
    expect(refusal.code).not.toBe(0);
    expect(refusal.output + refusal.error).toContain("EEXIST");
    expect(await readFile(join(checkout, extras), "utf8")).toBe("owner asset");
    expect(await readFile(join(checkout, "README.md"), "utf8")).toBe("owner notes");
    expect((await readdir(checkout)).filter(name => name !== extras).sort()).toEqual(originalNames.sort());
    expect((await readPinnedStandaloneIfcSite(checkout, installedPin)).size).toBe(10);

    await rm(join(candidate, extras));
    const retry = await stage(candidatePin);
    expect(retry).toMatchObject({ code: 0 });
    expect((await readPinnedStandaloneIfcSite(checkout, candidatePin)).size).toBe(10);
    expect(await readFile(join(checkout, extras), "utf8")).toBe("owner asset");
    expect(await readFile(join(checkout, "README.md"), "utf8")).toBe("owner notes");
  } finally {
    await rm(run, { recursive: true, force: true });
  }
});
