import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import test from "node:test";

const selection = resolve("🌎️hub/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts");
const manifestPath = resolve("🌎️hub/🧩️compositions/🔊️acoustic/🧩️component/📦️packages/🦀️rust/Cargo.toml");
const { trustedBootstrapSelectPackages, trustedBootstrapProfileIdV1 } = await import(pathToFileURL(selection).href);
const manifest = Bun.TOML.parse(readFileSync(manifestPath, "utf8"));

test("Acoustic is an explicitly selectable document component for Hub publication", () => {
  const chosen = trustedBootstrapSelectPackages("acoustic");
  assert.equal(chosen.length, 1);
  assert.deepEqual(chosen[0], {
    pluginId: "acoustic",
    cargoPackage: manifest.package.name,
    componentPackageId: manifest.package.metadata.component.package,
    outputName: "semio_hub_acoustic_component.wasm",
    linkedCodecRegistry: null,
    opensDocuments: true,
  });
  assert.equal(trustedBootstrapProfileIdV1(chosen), "local-acoustic-open-v1");
});
