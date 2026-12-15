import { expect, test } from "bun:test";
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { componentStageTargetV1 } from "../🟦️.ts";
import { parseDevPrototypeComponentV1 } from "../../../../🧑‍💻dev/🧩️contribution/🧬️schema/🟦️.ts";

const crate = (root: string, directory: string, name: string) => {
  mkdirSync(join(root, directory), { recursive: true });
  writeFileSync(join(root, directory, "Cargo.toml"), `[package]\nname = "${name}"\nversion = "0.1.0"\n[package.metadata.component]\npackage = "semio:owner-plugin"\n[package.metadata.semio]\ncomponent-kind = "plugin"\n`);
};
const declaration = { version: 1, pluginId: "owner-plugin", componentPackageId: "semio:owner-plugin", productionPackage: "owner-plugin-component", alternatePackage: "owner-plugin-prototype-component", manifest: "prototype/Cargo.toml", outputName: "owner_plugin_prototype_component.wasm", variants: ["owner-variant"], apps: ["owner.app#editor"] };

test("a prototype declaration substitutes the alternate crate and keeps production without one", () => {
  const root = mkdtempSync(join(tmpdir(), "prototype-target-"));
  try {
    crate(root, "production", "owner-plugin-component");
    crate(root, "prototype", "owner-plugin-prototype-component");
    const production = componentStageTargetV1(root, "production/Cargo.toml");
    expect(production.packageName).toBe("owner-plugin-component");
    expect(production.wasmOut).toBe("owner_plugin_component.wasm");
    expect(componentStageTargetV1(root, "production/Cargo.toml", undefined)).toEqual(production);
    const alternate = componentStageTargetV1(root, "production/Cargo.toml", parseDevPrototypeComponentV1(declaration));
    expect(alternate.packageName).toBe("owner-plugin-prototype-component");
    expect(alternate.wasmOut).toBe("owner_plugin_prototype_component.wasm");
    expect(alternate.pluginId).toBe(production.pluginId);
    expect(alternate.packageId).toBe(production.packageId);
    expect(alternate.manifestPath).toBe(join(root, "prototype/Cargo.toml"));
    expect(alternate.crateRoot).toBe(join(root, "prototype"));
    expect(() => componentStageTargetV1(root, "production/Cargo.toml", parseDevPrototypeComponentV1({ ...declaration, outputName: "other.wasm" }))).toThrow("differs from its prototype component declaration");
    expect(() => componentStageTargetV1(root, "production/Cargo.toml", parseDevPrototypeComponentV1({ ...declaration, pluginId: "other-plugin" }))).toThrow("differs from its prototype component declaration");
  } finally { rmSync(root, { recursive: true, force: true }); }
});
