import { expect, test } from "bun:test";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { sha256 } from "@noble/hashes/sha2.js";
import { publishStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";
import { closeStaticSite, serveStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🗄️host/🟦️.ts";
import sites from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json" with { type: "json" };
import fixture from "./dwg-preview-publication.json" with { type: "json" };

test("Pages accepts the preview bytes and refuses a changed package", async () => {
  const generated = join(dirname(fileURLToPath(import.meta.url)), "🗑️generated");
  await mkdir(generated, { recursive: true });
  const folder = await mkdtemp(join(generated, "h-"));
  try {
    const source = join(folder, "s"), preview = join(folder, "v"), pages = join(folder, "w");
    const { versioned: _versioned, documentStorage: _storage, ...metadata } = sites.dwg;
    const site = { ...metadata, requiredFiles: [fixture.asset] };
    await mkdir(source);
    for (const target of [preview, pages]) {
      await mkdir(join(target, ".git"), { recursive: true });
      await writeFile(join(target, "CNAME"), site.host + "\n");
    }
    await writeFile(join(source, "index.html"), fixture.index);
    await writeFile(join(source, fixture.asset), fixture.previewed);
    const input = { source, site, image: new Uint8Array() };
    const verifiedPreview = await publishStaticSite({ ...input, target: preview });
    const { server, origin } = await serveStaticSite(preview);
    let bytes: Buffer;
    try {
      const response = await fetch(new URL(fixture.asset, origin));
      expect(response.status).toBe(200);
      bytes = Buffer.from(await response.arrayBuffer());
    } finally { await closeStaticSite(server); }
    const hash = Buffer.from(sha256(bytes)).toString("hex");
    expect(verifiedPreview.files.find(file => file.path === fixture.asset)?.sha256).toBe(hash);

    await writeFile(join(source, fixture.asset), fixture.changed);
    await expect(publishStaticSite({ ...input, target: pages, verifiedPreview })).rejects.toThrow("Verified package changed after preview");
    expect(await Bun.file(join(pages, fixture.asset)).exists()).toBe(false);

    await writeFile(join(source, fixture.asset), fixture.previewed);
    const staged = await publishStaticSite({ ...input, target: pages, verifiedPreview });
    expect(staged.files).toEqual(verifiedPreview.files);
    expect(await readFile(join(pages, fixture.asset))).toEqual(bytes);
  } finally { await rm(folder, { recursive: true, force: true }); }
});
