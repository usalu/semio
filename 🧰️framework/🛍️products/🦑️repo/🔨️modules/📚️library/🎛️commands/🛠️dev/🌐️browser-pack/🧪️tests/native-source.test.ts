import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { COMPONENT_RECEIPT_FILE, COMPONENT_RECEIPT_SCHEMA_ID, COMPONENT_TARGET, encodeComponentReceiptV1 } from "../../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🧬️schema/🟦️.ts";
import { COMPONENT_SOURCES_FILE, componentSourcesV1, encodeComponentSourcesV1 } from "../../../../../../../💻️os/🔨️modules/🔌️plugin/🖨️describe/🏷️component-receipt/🌳️sources/🟦️.ts";
import { verifyDrawNativeSourcesV1 } from "../🧾️native-source/🟦️.ts";

test("Draw release requires a source roster bound to the held native receipt and current workspace", async () => {
  const workspace = await mkdtemp(join(process.env.SEMIO_TICKET_DIR ?? tmpdir(), "draw-native-source-"));
  try {
    const viteOutput = join(workspace, "out");
    const module = join(viteOutput, "🔌️plugin-modules", "🖍️draw");
    const source = "input.rs";
    const original = "pub const DRAW: u8 = 1;\n";
    const sha = createHash("sha256").update(original).digest("hex");
    const sources = componentSourcesV1([[source, sha]]);
    const check = () => verifyDrawNativeSourcesV1(workspace, viteOutput);
    await mkdir(module, { recursive: true });
    await writeFile(join(workspace, source), original);
    expect(check).toThrow("receipt-missing");
    const receipt = {
      schema: COMPONENT_RECEIPT_SCHEMA_ID,
      pluginId: "draw",
      packageId: "semio:draw",
      profile: "release" as const,
      target: COMPONENT_TARGET,
      wasmSha256: sha,
      wasmBytes: 8,
      semanticDescriptorSha256: sha,
      sourceTreeDigest: sources.sourceTreeDigest,
      provenanceSha256: sha,
      toolchain: "rustc 1.94.0 (1234567890123456789012345678901234567890)",
    };
    const receiptPath = join(module, COMPONENT_RECEIPT_FILE);
    await writeFile(receiptPath, encodeComponentReceiptV1(receipt));
    expect(check).toThrow("sources-missing");
    await writeFile(join(module, COMPONENT_SOURCES_FILE), encodeComponentSourcesV1(sources));
    expect(check).not.toThrow();
    await writeFile(join(workspace, source), original.replace("1", "2"));
    expect(check).toThrow("input.rs");
    await writeFile(receiptPath, encodeComponentReceiptV1({ ...receipt, sourceTreeDigest: sha }));
    expect(check).toThrow("sources-unbound");
  } finally {
    await rm(workspace, { recursive: true, force: true });
  }
});
