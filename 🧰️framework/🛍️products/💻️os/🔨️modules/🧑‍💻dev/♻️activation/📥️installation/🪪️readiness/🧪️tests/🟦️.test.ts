import { expect, test } from "bun:test";
import cases from "./🔣️.json";
import { matchesInstalledExtensionV1, installedExtensionBytesMatchV1, createSerialPublicationV1 } from "../🟦️.ts";

test("lazy extension readiness requires the owned receipt and bridge", () => {
  for (const row of cases) expect(matchesInstalledExtensionV1({ extensionId:"demo", directoryName:"demo-dir", moduleUrl:"/ext/demo-dir/🌉️bridge.js", packageHash:row.hash, installedAt:row.rebuiltAt }, { pluginId:"demo", directoryName:"demo-dir", moduleUrl:"/ext/demo-dir/🌉️bridge.js", artifactSha256:"owned", rebuiltAt:21 }, row.bridge)).toBe(row.expected);
});


test("installed bytes follow the canonical JavaScript rewrite and retain exact Wasm", async () => {
  const { mkdtempSync, mkdirSync, writeFileSync, rmSync } = await import("node:fs");
  const { join } = await import("node:path");
  const { tmpdir } = await import("node:os");
  const { rewritePreview2ShimImportSource, PREVIEW2_VENDOR_RELATIVE } = await import("../../../../../🔌️plugin/🌐️browser-bundle/🕸️imports/🟦️.ts");
  const { MODULE_PLUGIN_ROUTE } = await import("../../../../../🔌️plugin/📇️registry/📦️deployment/🟦️.ts");
  const root = mkdtempSync(join(process.env.SEMIO_TEST_ARTIFACT_DIR ?? tmpdir(), "semio-lazy-install-")), source = join(root,"source"), installed = join(root,"installed");
  try {
    mkdirSync(source); mkdirSync(installed);
    const js = 'import { x } from "@bytecodealliance/preview2-shim/io";';
    writeFileSync(join(source,"🌉️bridge.js"), js);
    writeFileSync(join(installed,"🌉️bridge.js"), rewritePreview2ShimImportSource(js, `../..${MODULE_PLUGIN_ROUTE}/${PREVIEW2_VENDOR_RELATIVE}/`));
    writeFileSync(join(source,"component.wasm"), new Uint8Array([0,97,115,109]));
    writeFileSync(join(installed,"component.wasm"), new Uint8Array([0,97,115,109]));
    writeFileSync(join(source,".semio-artifact.json"), "source owner");
    writeFileSync(join(installed,".semio-artifact.json"), "extension destination owner");
    expect(await installedExtensionBytesMatchV1(source, installed)).toBe(true);
    writeFileSync(join(installed,"component.wasm"), new Uint8Array([0,97,115,108]));
    expect(await installedExtensionBytesMatchV1(source, installed)).toBe(false);
  } finally { rmSync(root, {recursive:true,force:true}); }
});


test("publication serializes receipt ownership and canceled waiters do not publish", async () => {
  const publish = createSerialPublicationV1();
  const trace: string[] = [];
  let release!: () => void;
  const gate = new Promise<void>(resolve => { release = resolve; });
  const first = publish(new AbortController().signal, async () => { trace.push("first-start"); await gate; trace.push("first-end"); });
  const abort = new AbortController();
  const canceled = publish(abort.signal, async () => { trace.push("canceled"); });
  const third = publish(new AbortController().signal, async () => { trace.push("third"); });
  abort.abort();
  await Promise.resolve();
  expect(trace).toEqual(["first-start"]);
  release();
  await first;
  await expect(canceled).rejects.toThrow();
  await third;
  expect(trace).toEqual(["first-start", "first-end", "third"]);
});
