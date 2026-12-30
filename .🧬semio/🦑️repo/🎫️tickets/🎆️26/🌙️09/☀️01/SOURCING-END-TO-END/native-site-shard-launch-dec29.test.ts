import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { publishStaticSiteV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️site/📦️publication/🟦️.ts";
import { shardWorkerUrl, SHARD_WORKER_URL } from "../../../../../../../🧰️framework/🔨️modules/🎭️actor/🧵️shard-runtime/🟦️.ts";
import { stampNativeSiteWorkerV1 } from "../../../../../../../🧰️framework/🔨️modules/🖼️assets/🌐️published-page/🏷️publication/🟦️.ts";

test("the native Pages publisher carries its direct-core revision to the actual shard launcher", async () => {
  const origin = "https://sourcing.semio-tech.com";
  const html = "<!DOCTYPE html><html><head><title>Sourcing</title></head><body></body></html>";
  const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
  const scratch = await mkdtemp(join(generated, "route-"));
  try {
    for (const kind of ["ordinary", "packed", "direct"]) {
      let documentHtml = html, revision: string | null = null;
      if (kind !== "ordinary") {
        const source = join(scratch, kind + "-in"), output = join(scratch, kind + "-out");
        await mkdir(source);
        await writeFile(join(source, "index.html"), html);
        if (kind === "packed") await writeFile(join(source, "🧾️packed.json"), '{"schema":"semio.web.packed-files/v1","files":[]}');
        const receipt = await publishStaticSiteV1(source, output);
        documentHtml = await readFile(join(output, "index.html"), "utf8");
        if (kind === "direct") revision = receipt.site;
      }
      const dom = new JSDOM(documentHtml, { url: origin });
      const prior = Object.getOwnPropertyDescriptor(globalThis, "document");
      try {
        Object.defineProperty(globalThis, "document", { configurable: true, value: dom.window.document });
        const actual = new URL(shardWorkerUrl(), origin);
        expect(actual.pathname).toBe(new URL(SHARD_WORKER_URL, origin).pathname);
        expect(actual.searchParams.get("semio-site")).toBe(revision);
        expect(new URL(stampNativeSiteWorkerV1("/worker.js?diagnostics=1"), origin).searchParams.get("diagnostics")).toBe("1");
        const external = "https://foreign.invalid/worker.js";
        expect(stampNativeSiteWorkerV1(external)).toBe(external);
      } finally {
        if (prior) Object.defineProperty(globalThis, "document", prior);
        else Reflect.deleteProperty(globalThis, "document");
        dom.window.close();
      }
    }
  } finally { await rm(scratch, { recursive: true, force: true }); }
});
