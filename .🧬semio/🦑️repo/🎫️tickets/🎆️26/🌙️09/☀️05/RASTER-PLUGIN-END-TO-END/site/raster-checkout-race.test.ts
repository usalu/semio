import { expect, test } from "bun:test";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { publishStaticSite } from "../../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";
import fixture from "./raster-checkout-race.json" with { type: "json" };

test("a verified Raster successor cannot replace a checkout that advanced during its browser proof", async () => {
  const generated = resolve(import.meta.dir, "../🗑️generated");
  await mkdir(generated, { recursive: true });
  const work = await mkdtemp(join(generated, "pr-"));
  const source = join(work, "source"), target = join(work, "checkout");
  const receiptPath = join(target, ".static-site.json");
  const text = { en: "Raster", de: "Raster" };
  const site = { host: fixture.host, panes: ["editor"], name: "Raster", title: text, description: text, image: "image.png", imageAlt: text };
  const publication = { source, target, site, image: new Uint8Array([137, 80, 78, 71]) };
  const publish = async (label: string, expectedPreviousReceiptSha256?: string | null) => {
    await writeFile(join(source, "index.html"), `<!doctype html><html><head></head><body>${label}</body></html>`);
    return publishStaticSite({ ...publication, expectedPreviousReceiptSha256 });
  };
  const sha = async (bytes: Uint8Array) => Buffer.from(await crypto.subtle.digest("SHA-256", bytes)).toString("hex");
  try {
    await mkdir(source);
    await mkdir(join(target, ".git"), { recursive: true });
    await writeFile(join(target, "CNAME"), fixture.host);
    await publish(fixture.releases[0]!, null);
    const approvedPrevious = await sha(await readFile(receiptPath));
    await publish(fixture.releases[1]!);
    const concurrent = await readFile(receiptPath);
    await expect(publish(fixture.releases[2]!, approvedPrevious)).rejects.toThrow(fixture.refusal);
    await expect(publish(fixture.releases[2]!, null)).rejects.toThrow(fixture.refusal);
    expect(await readFile(receiptPath)).toEqual(concurrent);
    expect(await readFile(join(target, "index.html"), "utf8")).toContain(fixture.releases[1]!);
    await publish(fixture.releases[2]!, await sha(concurrent));
    expect(await readFile(join(target, "index.html"), "utf8")).toContain(fixture.releases[2]!);
  } finally { await rm(work, { recursive: true, force: true }); }
});
