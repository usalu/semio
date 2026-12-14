import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import TOML from "@iarna/toml";
import fixture from "./🔣️.json";

test("Sourcing members own a separate workspace and Hub excludes it", async () => {
  const root = process.cwd(), manifest = `🌎️hub/${fixture.child}/Cargo.toml`;
  const { cargoWorkspaceForManifest, cargoWorkspaceMembers } = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts"));
  const source = readFileSync(join(root, manifest), "utf8"), hub = readFileSync(join(root, "🌎️hub/Cargo.toml"), "utf8");
  expect(Bun.TOML.parse(source)).toEqual(TOML.parse(source));
  expect(Bun.TOML.parse(hub)).toEqual(TOML.parse(hub));
  const owner = cargoWorkspaceForManifest(root, manifest);
  expect(cargoWorkspaceMembers(root, owner).map(row => row.name).sort()).toEqual(fixture.members);
  const upstream = TOML.parse(hub) as any;
  expect(upstream.workspace.exclude).toContain(fixture.child);
  expect(upstream.workspace.members.some((path: string) => path.startsWith(fixture.child + "/"))).toBe(false);
  const hubOwner = cargoWorkspaceForManifest(root, "🌎️hub/Cargo.toml");
  expect(cargoWorkspaceMembers(root, hubOwner).some(row => fixture.members.includes(row.name))).toBe(false);
  const { componentPassPlanV1 } = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🟦️.ts"));
  const passes = componentPassPlanV1(root, new Set(["sourcing"]), "prototype").passes;
  expect(passes).toHaveLength(1);
  expect(passes[0].manifest).toBe(join(root, manifest));
  expect(passes[0].packages.map((row: { name: string }) => row.name)).toEqual(["semio-hub-sourcing-component"]);
});

test("Sourcing components use the registered runtime Cargo profile", async () => {
  const root = process.cwd();
  const path = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🎚️mode/🦀️profile";
  const policy = JSON.parse(readFileSync(join(root, path, "📋️constraints/🔣️.json"), "utf8"));
  const { renderCargoProfileConfigurationV1 } = await import(join(root, path, "🟦️.ts"));
  for (const owner of fixture.componentOwners) {
    expect(policy.owners[owner]).toBe(fixture.profileGroup);
    const rendered = renderCargoProfileConfigurationV1({ version: 1, mode: "prototype", target: "wasm32-wasip2", producer: "wasm-component", operation: "build" }, owner, "repository");
    const source = rendered.selectors.join("\n");
    expect(Bun.TOML.parse(source)).toEqual(TOML.parse(source));
  }
});
