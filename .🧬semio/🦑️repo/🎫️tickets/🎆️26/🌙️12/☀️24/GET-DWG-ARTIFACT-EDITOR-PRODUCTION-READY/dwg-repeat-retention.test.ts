import { expect, test } from "bun:test";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { sha256 } from "@noble/hashes/sha2.js";
import { publishStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";
import sites from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json" with { type: "json" };
import fixture from "./dwg-repeat-release.json" with { type: "json" };

test("unknown deployed generation remains owned and readable across repeated staging", async () => {
  const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
  await mkdir(generated, { recursive: true });
  const folder = await mkdtemp(join(generated, "retention-"));
  try {
    const target = join(folder, "pages");
    await mkdir(join(target, ".git"), { recursive: true });
    await writeFile(join(target, "CNAME"), sites.dwg.host + "\n");
    const site = { ...sites.dwg, requiredFiles: ["index.html"] };
    for (const { id, asset } of fixture.releases) {
      const source = join(folder, id);
      await mkdir(join(source, "r", id), { recursive: true });
      await writeFile(join(source, "index.html"), `<html><head></head><body>${id}</body></html>`);
      await writeFile(join(source, "semio-site.json"), JSON.stringify({ version: 1, files: [], entries: [`/r/${id}/semio-boot.js`], release: id }));
      await writeFile(join(source, "r", id, "semio-boot.js"), asset);
      const receipt = await publishStaticSite({ source, target, site, image: new Uint8Array() });
      for (const retained of fixture.releases.slice(0, fixture.releases.findIndex(release => release.id === id) + 1)) {
        const name = `r/${retained.id}/semio-boot.js`;
        expect(await readFile(join(target, name), "utf8")).toBe(retained.asset);
        expect(receipt.files.find(file => file.path === name)?.sha256).toBe(Buffer.from(sha256(new TextEncoder().encode(retained.asset))).toString("hex"));
      }
    }
  } finally { await rm(folder, { recursive: true, force: true }); }
});
