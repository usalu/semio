import { strict as assert } from "node:assert";
import { mkdirSync, mkdtempSync, writeFileSync, readFileSync } from "node:fs";
import { dirname, join } from "node:path";

const workspace = process.cwd();
const { trustedBootstrapPreflightComponentsV1, trustedBootstrapPreflightDescriptorsV1,
  trustedBootstrapPreflightSelectionV1, trustedBootstrapSelectPackages } = await import(
  join(workspace, "🌎️hub/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts"));
const selection = trustedBootstrapSelectPackages("stdio,stdio-text,gis,sourcing,space");

if (process.argv[2] === "current") {
  trustedBootstrapPreflightSelectionV1(workspace, selection);
  trustedBootstrapPreflightDescriptorsV1(workspace, selection);
} else {
  const project = JSON.parse(readFileSync(join(workspace, "✏️s/🧑‍💻dev/📋️project.json"), "utf8"));
  const ownerOutput = project.targets.generate.outputs[0].replace("{workspaceRoot}/", "");
  const fixture = mkdtempSync(join(import.meta.dirname, "🗑️generated", "preflight-"));
  const registry = join(fixture, ownerOutput, "🔌️plugins.json");
  const remedy = "repo run " + project.name + ":generate";
  const checks = [trustedBootstrapPreflightSelectionV1, trustedBootstrapPreflightDescriptorsV1,
    trustedBootstrapPreflightComponentsV1];
  for (const preflight of checks) {
    assert.throws(() => preflight(fixture, selection), (error: Error) => error.message.endsWith(remedy));
  }
  mkdirSync(dirname(registry), { recursive: true });
  writeFileSync(registry, "[]");
  for (const preflight of checks) {
    assert.throws(() => preflight(fixture, selection), (error: Error) => error.message.endsWith(remedy));
  }
  console.log("All three preflights point to the owner target for an absent or incomplete registry.");
}
