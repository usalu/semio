import { expect, test } from "bun:test";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { sha256 } from "@noble/hashes/sha2.js";
import { publishStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";
import sites from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json" with { type: "json" };
import fixture from "./dwg-repeat-release.json" with { type: "json" };

test("repeat staging preserves an explicitly confirmed deployed release", async () => {
  const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
  await mkdir(generated, { recursive: true });
  const folder = await mkdtemp(join(generated, "repeat-"));
  try {
    const target = join(folder, "pages");
    await mkdir(join(target, ".git"), { recursive: true });
    await writeFile(join(target, "CNAME"), sites.dwg.host + "\n");
    const site = { ...sites.dwg, requiredFiles: ["index.html"] };
    const sources = await Promise.all(fixture.releases.map(async ({ id, asset }) => {
      const source = join(folder, id);
      await mkdir(join(source, "r", id), { recursive: true });
      await writeFile(join(source, "index.html"), `<html><head></head><body>${id}</body></html>`);
      await writeFile(join(source, "semio-site.json"), JSON.stringify({ version: 1, files: [], entries: [`/r/${id}/semio-boot.js`], release: id }));
      await writeFile(join(source, "r", id, "semio-boot.js"), asset);
      return source;
    }));
    const [a, b, c] = fixture.releases;
    const publish = (index: number, deployedRelease?: string) => publishStaticSite({ source: sources[index]!, target, site, image: new Uint8Array(), deployedRelease });
    const first = await publish(0);
    const hash = Buffer.from(sha256(new TextEncoder().encode(a!.asset))).toString("hex");
    expect(first.files.find(file => file.path === `r/${a!.id}/semio-boot.js`)?.sha256).toBe(hash);
    const interrupted = new AbortController();
    interrupted.abort();
    await expect(publishStaticSite({ source: sources[1]!, target, site, image: new Uint8Array(), deployedRelease: a!.id, signal: interrupted.signal })).rejects.toThrow();
    expect(await readFile(join(target, "r", a!.id, "semio-boot.js"), "utf8")).toBe(a!.asset);
    await publish(1, a!.id);
    const repeated = await publish(1);
    expect(repeated.deployedRelease).toBe(a!.id);
    const third = await publish(2);
    expect(third.deployedRelease).toBe(a!.id);
    expect(await readFile(join(target, "r", a!.id, "semio-boot.js"), "utf8")).toBe(a!.asset);
    expect(await readFile(join(target, "r", b!.id, "semio-boot.js"), "utf8")).toBe(b!.asset);
    expect(await readFile(join(target, "r", c!.id, "semio-boot.js"), "utf8")).toBe(c!.asset);
  } finally { await rm(folder, { recursive: true, force: true }); }
});
