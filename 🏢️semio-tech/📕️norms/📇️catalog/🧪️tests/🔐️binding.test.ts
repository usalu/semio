import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join, posix } from "node:path";
import type { CatalogObservationV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🧾️catalog-receipt/🟦️.ts";
import { writeCatalogReceiptV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🧾️catalog-receipt/🟦️.ts";
import { componentModuleOwnerV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📦️deployment/🟦️.ts";
import type { BrowserReceiptV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️browser-receipt/🟦️.ts";
import { captureBrowserReceiptV1 } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/🏗️materialization/🧾️browser-receipt/🟦️.ts";
import { requireNormsDescriptorBindingV1, verifyNormsCatalogBindingV1 } from "../🔐️binding/🟦️.ts";
import { normsCatalogDescriptorViewV1 } from "../🌳️descriptor-view/🟦️.ts";
import { normsCatalogPublicationV1 } from "../🟦️.ts";
import fixture from "./🔐️binding.json" with { type: "json" };

test("catalog observations and browser receipt bind exactly one matching descriptor", () => {
  const db = new Database(":memory:");
  try {
    db.exec("CREATE TABLE observations(kind TEXT, path TEXT, digest TEXT); CREATE TABLE files(path TEXT, digest TEXT)");
    for (const row of fixture.cases) {
      db.exec("DELETE FROM observations; DELETE FROM files");
      for (const [kind, path, digest] of row.inputs) db.query("INSERT INTO observations VALUES (?, ?, ?)").run(kind!, path!, digest!);
      for (const file of row.files) db.query("INSERT INTO files VALUES (?, ?)").run(file.path, file.sha256);
      const oracle = db.query("SELECT (SELECT count(*) FROM observations WHERE kind='bytes' AND path=?)=1 AND (SELECT count(*) FROM files WHERE path=?)=1 AND (SELECT digest FROM observations WHERE kind='bytes' AND path=?)=(SELECT digest FROM files WHERE path=?) AS accepted").get("owner/🔣️.json", "🔣️.json", "owner/🔣️.json", "🔣️.json") as { accepted: number };
      const actual = () => requireNormsDescriptorBindingV1(row.inputs as unknown as CatalogObservationV1[], "owner/🔣️.json", { files: row.files } as BrowserReceiptV1);
      expect(Boolean(oracle.accepted)).toBe(row.accepted);
      if (row.accepted) expect(actual).not.toThrow(); else expect(actual).toThrow();
    }
  } finally { db.close(); }
});

test("verifies selected catalog and actual browser receipt files against the explicit cut", async () => {
  const base = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!base) throw Error("Ticket artifact directory required");
  mkdirSync(base, { recursive: true });
  const root = mkdtempSync(join(base, "norms-binding-")), catalog = join(root, "catalog"), modules = join(root, "modules"), cut = "c".repeat(64);
  const hash = (text: string) => createHash("sha256").update(text).digest("hex");
  const write = (path: string, value: string) => { mkdirSync(join(path, ".."), { recursive: true }); writeFileSync(path, value); };
  try {
    const observations: CatalogObservationV1[] = [], entries = [], descriptors = new Map<string, Uint8Array>();
    const browserFiles: [string, [string, number, string][]][] = [];
    for (const [index, owner] of normsCatalogPublicationV1().contributions[0]!.packageRoots.entries()) {
      const cratePath = `${owner}/📦️packages/🦀️rust`, pluginId = `fixture-${index}`, packageName = `fixture-${index}-component`, directoryName = `${["📒️", "📗️", "⛰️", "📙️", "📓️", "📇️"][index]}fixture-${index}`;
      const manifest = `[package]\nname = "${packageName}"\n[package.metadata.component]\npackage = "semio:${pluginId}"\n[package.metadata.semio]\nrole = "hub"\ndeployment-directory = "${directoryName}"\ncomponent-kind = "plugin"\n`;
      const descriptor = `{ "plugin": "${pluginId}" }\n`, manifestPath = `${cratePath}/Cargo.toml`, descriptorPath = posix.join(cratePath, "../..", "🔣️.json"), ownerKey = componentModuleOwnerV1(cratePath);
      write(join(root, manifestPath), manifest); write(join(root, descriptorPath), descriptor);
      descriptors.set(descriptorPath, Buffer.from(descriptor));
      observations.push(["text", manifestPath, hash(manifest)], ["bytes", descriptorPath, hash(descriptor)]);
      entries.push({ pluginId, packageId: `semio:${pluginId}`, cratePath, packageName, wasmOut: `${packageName.replaceAll("-", "_")}.wasm`, directoryName, role: "plugin", consumes: [], dependsOn: [], capabilities: [], contributes: [], activationEvents: [], extensionPoints: [], executionMode: "isolated" });
      const directory = join(modules, directoryName), file = join(directory, "🔣️.json");
      write(file, descriptor); write(join(directory, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: ownerKey, files: ["🔣️.json"] }));
      const browser = await captureBrowserReceiptV1(new Map([["🔣️.json", file]]), { owner: ownerKey, plugin: pluginId, package: packageName, profile: "release", sourceTreeDigest: "a".repeat(64), provenanceSha256: "b".repeat(64), sourceCutDigest: cut });
      write(join(modules, ".r", directoryName, "receipt.json"), JSON.stringify(browser));
      browserFiles.push([directoryName, browser.files.map(row => [row.path, row.bytes, row.sha256])]);
    }
    write(join(catalog, "📣️publication.json"), JSON.stringify(normsCatalogPublicationV1()));
    write(join(catalog, "🔌️plugins.json"), JSON.stringify(entries)); write(join(catalog, "🎠️playgrounds.json"), JSON.stringify(entries.map((entry, index) => ({ variant: entry.pluginId, pluginId: entry.pluginId, cratePath: entry.cratePath, aliases: [], examples: [], engines: [], assets: [], ports: { react: 7000 + index, wgpu: 7100 + index } }))));
    write(join(catalog, "📇️catalog.json"), JSON.stringify({ version: 1, entries, playgrounds: JSON.parse(readFileSync(join(catalog, "🎠️playgrounds.json"), "utf8")), sources: [], catalogPlaygrounds: [], diagnostics: [] }));
    writeCatalogReceiptV1(root, catalog, observations);
    const input = { sourceRoot: root, catalogRoot: catalog, moduleRoot: modules, sourceCutDigest: cut };
    const selected = await verifyNormsCatalogBindingV1(input);
    expect(selected.projection.entries).toHaveLength(6);
    const sorted = browserFiles.toSorted(([a], [b]) => Buffer.compare(Buffer.from(a), Buffer.from(b)));
    expect(selected.browserOutputsDigest).toBe(new Bun.CryptoHasher("sha256").update(JSON.stringify([cut, sorted])).digest("hex"));
    const firstDescriptor = [...descriptors.keys()][0]!, capturedDescriptor = join(root, firstDescriptor);
    const originalDescriptor = readFileSync(capturedDescriptor);
    rmSync(capturedDescriptor);
    await expect(verifyNormsCatalogBindingV1(input)).rejects.toThrow("stale");
    const overlay = normsCatalogDescriptorViewV1(root, descriptors);
    const borrowed = overlay.readBytes(firstDescriptor); borrowed[0] = 0;
    expect(overlay.readText(firstDescriptor)).toBe(originalDescriptor.toString("utf8"));
    expect(() => normsCatalogDescriptorViewV1(root, new Map(descriptors).set("Cargo.toml", originalDescriptor))).toThrow("roster");
    expect((await verifyNormsCatalogBindingV1({ ...input, descriptors })).projection.entries).toHaveLength(6);
    writeFileSync(capturedDescriptor, originalDescriptor);
    await expect(verifyNormsCatalogBindingV1({ ...input, sourceCutDigest: "d".repeat(64) })).rejects.toThrow();
    const first = entries[0]!, browserFile = join(modules, first.directoryName, "🔣️.json"), original = readFileSync(browserFile, "utf8");
    writeFileSync(browserFile, "changed"); await expect(verifyNormsCatalogBindingV1(input)).rejects.toThrow(); writeFileSync(browserFile, original);
    const receiptPath = join(modules, ".r", first.directoryName, "receipt.json"), receiptText = readFileSync(receiptPath, "utf8"), browserReceipt = JSON.parse(receiptText) as BrowserReceiptV1;
    writeFileSync(browserFile, "other descriptor");
    writeFileSync(receiptPath, JSON.stringify(await captureBrowserReceiptV1(new Map([["🔣️.json", browserFile]]), browserReceipt.identity)));
    await expect(verifyNormsCatalogBindingV1(input)).rejects.toThrow("Catalog descriptor");
    writeFileSync(browserFile, original); writeFileSync(receiptPath, receiptText);
    const directory = join(modules, first.directoryName), markerPath = join(directory, ".semio-artifact.json"), originalMarker = readFileSync(markerPath, "utf8"), core = join(directory, "core.wasm.gz.bin");
    writeFileSync(core, "replacement browser artifact");
    const files = new Map([["🔣️.json", browserFile], ["core.wasm.gz.bin", core]]);
    writeFileSync(markerPath, JSON.stringify({ ...JSON.parse(originalMarker), files: [...files.keys()] }));
    writeFileSync(receiptPath, JSON.stringify(await captureBrowserReceiptV1(files, browserReceipt.identity)));
    expect((await verifyNormsCatalogBindingV1(input)).browserOutputsDigest).not.toBe(selected.browserOutputsDigest);
    rmSync(core); writeFileSync(markerPath, originalMarker); writeFileSync(receiptPath, receiptText);
    writeFileSync(join(catalog, "📇️catalog.json"), JSON.stringify({ version: 1, entries: [], playgrounds: [], sources: [], catalogPlaygrounds: [], diagnostics: [] })); await expect(verifyNormsCatalogBindingV1(input)).rejects.toThrow("stale");
    writeCatalogReceiptV1(root, catalog, observations); await expect(verifyNormsCatalogBindingV1(input)).rejects.toThrow("component roots");
  } finally { rmSync(root, { recursive: true, force: true }); }
});
