import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { componentSourcesV1, encodeComponentSourcesV1, readComponentSourceVerdictV1, readComponentSourceVerdictAsyncV1 } from "../../../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { encodeComponentReceiptV1 } from "../../../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { verifyDrawNativeSourcesV1 } from "../🟦️.ts";

const ticket = join(process.cwd(), ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END/🗑️generated");

test("async native source verdict preserves parity and can be cancelled", async () => {
  await mkdir(ticket, { recursive: true });
  const root = await mkdtemp(join(ticket, "native-source-")), module = join(root, "vite/🔌️plugin-modules/🖍️draw");
  try {
    await mkdir(module, { recursive: true });
    const rows: Array<readonly [string, string | null]> = [];
    for (let i = 0; i < 300; i++) {
      const name = "source-" + i, value = "input-" + i;
      await writeFile(join(root, name), value);
      rows.push([name, createHash("sha256").update(value).digest("hex")]);
    }
    rows.push(["missing", null]);
    const sources = componentSourcesV1(rows);
    const receipt = { schema: "semio.plugin.component-receipt/v1" as const, pluginId: "draw", packageId: "semio:draw", profile: "release" as const, target: "wasm32-wasip2" as const, wasmSha256: "1".repeat(64), wasmBytes: 14056513, semanticDescriptorSha256: "2".repeat(64), toolchain: "rustc 1.99.0-nightly (9f36de775bc636c8e88c31a173c2bcb6995956a0)", sourceTreeDigest: sources.sourceTreeDigest, provenanceSha256: "4".repeat(64) };
    await writeFile(join(module, "🧾️receipt.json"), encodeComponentReceiptV1(receipt));
    await writeFile(join(module, "🧾️sources.json"), encodeComponentSourcesV1(sources));
    const check = async () => expect(await readComponentSourceVerdictAsyncV1(module, root, {})).toEqual(readComponentSourceVerdictV1(module, root, {}));
    await check();
    await verifyDrawNativeSourcesV1(root, join(root, "vite"));
    await writeFile(join(root, "source-1"), "changed");
    await writeFile(join(root, "missing"), "created");
    await check();
    await expect(verifyDrawNativeSourcesV1(root, join(root, "vite"))).rejects.toThrow("changed source inputs");
    const signal = new AbortController(), progress: number[] = [];
    const scanning = readComponentSourceVerdictAsyncV1(module, root, {}, signal.signal, (done) => { progress.push(done); signal.abort(); });
    await expect(scanning).rejects.toThrow();
    expect(progress).toEqual([256]);
    let callbacks = 0;
    await expect(readComponentSourceVerdictAsyncV1(module, root, {}, undefined, () => { callbacks += 1; throw Error("progress stopped"); })).rejects.toThrow("progress stopped");
    await new Promise(resolve => setTimeout(resolve, 10));
    expect(callbacks).toBe(1);
    await rm(join(module, "🧾️receipt.json"));
    await check();
    await writeFile(join(module, "🧾️receipt.json"), encodeComponentReceiptV1({ ...receipt, sourceTreeDigest: "5".repeat(64) }));
    await check();
    await writeFile(join(module, "🧾️receipt.json"), encodeComponentReceiptV1(receipt));
    await rm(join(module, "🧾️sources.json"));
    await check();
    await writeFile(join(module, "🧾️sources.json"), "bad");
    await check();
  } finally { await rm(root, { recursive: true, force: true }); }
});
