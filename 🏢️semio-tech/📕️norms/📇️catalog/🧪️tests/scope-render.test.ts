import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { APP_CHANNEL_VERSION } from "../../../../🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts";
import { renderCatalogFiles } from "../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📽️projection/🟦️.ts";
import { normsCatalogDescriptorViewV1 } from "../🌳️descriptor-view/🟦️.ts";
import { normsCatalogPublicationV1 } from "../🟦️.ts";
import fixture from "./scope-render.json" with { type: "json" };

const descriptor = (id: string, appChannelVersion: number) => JSON.stringify({
  descriptorVersion: 1, packageId: `semio:${id}`, role: "plugin", execution: "isolated", executionProtocol: { appChannelVersion }, quotas: {}, contributions: {},
  manifest: { pluginId: id, label: { native: { en: id, de: id }, reuse: { en: id, de: id } }, version: "1.0.0", apps: [], examples: [], capabilities: [], topicContributions: [], commands: [], artifactKinds: [] },
});

test("the strict Norms render uses only its selected managed descriptors", () => {
  const artifacts = process.env.SEMIO_TEST_ARTIFACT_DIR;
  if (!artifacts) throw Error("Ticket artifact directory required");
  const root = mkdtempSync(join(artifacts, "norms-render-")), publication = normsCatalogPublicationV1();
  const roots = publication.contributions[0]!.packageRoots;
  const write = (file: string, contents: string) => { const path = join(root, file); mkdirSync(dirname(path), { recursive: true }); writeFileSync(path, contents); };
  const source = (owner: string, id: string, index: number) => {
    write(`${owner}/📦️packages/🦀️rust/Cargo.toml`, `[package]\nname = "${id}-component"\n[package.metadata.component]\npackage = "semio:${id}"\n[package.metadata.semio]\nrole = "hub"\ncomponent-kind = "plugin"\ndeployment-directory = "${index === roots.length ? "📐️" : ["📒️", "📗️", "⛰️", "📙️", "📓️", "📇️"][index]}${id}"\n`);
    write(`${owner}/🔣️.json`, descriptor(id, APP_CHANNEL_VERSION - 1));
  };
  try {
    roots.forEach((owner, index) => source(owner, fixture.selected[index]!, index));
    source(fixture.unrelatedRoot, fixture.unrelated, roots.length);
    const managed = new Map(roots.map((owner, index) => [`${owner}/🔣️.json`, Buffer.from(descriptor(fixture.selected[index]!, APP_CHANNEL_VERSION))]));
    const view = normsCatalogDescriptorViewV1(root, managed);
    const result = renderCatalogFiles(root, view, "refuse", publication);
    expect(result.entries.map(row => row.pluginId)).toEqual(fixture.selected);
    expect(result.diagnostics).toEqual([]);
    expect(() => renderCatalogFiles(root, undefined, "refuse", publication)).toThrow("stale-channel descriptors refused");
    const wider = { ...publication, contributions: [{ ...publication.contributions[0]!, packageRoots: [...roots, fixture.unrelatedRoot] }] };
    expect(() => renderCatalogFiles(root, view, "refuse", wider)).toThrow(fixture.unrelated);
  } finally { rmSync(root, { recursive: true, force: true }); }
});
