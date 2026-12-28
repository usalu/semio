import { expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { cargoDependencyFetchArgumentsV1, repositoryCargoConfigurationPathV1, snapshotSourceV1, adoptedCargoSelectionKeyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/📥️dependencies/🟦️.ts";
import { cargoWorkspaceForManifest } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";
import { nativeBuildPassInputRequestsV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts";

const workspace = process.cwd(), sourceRoot = process.env.SEMIO_TEST_RETAINED_ROOT ?? "", manifest = join(sourceRoot, "🌎️hub/Cargo.toml"), lock = join(sourceRoot, "🌎️hub/Cargo.lock");
const sha = (path: string) => createHash("sha256").update(readFileSync(path)).digest("hex");

test.skipIf(!sourceRoot)("the retained Hub pass uses its exact cut manifest, lock, config and locked fetch grant", () => {
  const scope = cargoWorkspaceForManifest(sourceRoot, "🌎️hub/Cargo.toml");
  expect(scope.manifest).toBe("🌎️hub/Cargo.toml"); expect(scope.lock).toBe("🌎️hub/Cargo.lock");
  expect(sha(manifest)).toBe("e51de1ecdf56215786bf74ce43d3a4f120adfa0a8021d45b07d4ff40b9070b45");
  expect(sha(lock)).toBe("3ad7f640e32e99723719281f016cd21c6e1df1708727a9a8efcdee33e8380fb3");
  expect(sha(join(sourceRoot, ".cargo/config.toml"))).toBe("3906a0566cbc0aaba0a87029a99f9e410beb6883aacf902d2c9c554720b98953");
  expect(snapshotSourceV1({ workspace, sourceRoot }, manifest)).toBe(true);
  expect(repositoryCargoConfigurationPathV1({ workspace, sourceRoot }, manifest)).toBe(join(sourceRoot, ".cargo/config.toml"));
  expect(cargoDependencyFetchArgumentsV1(manifest, { offline: false })).toEqual(["fetch", "--locked", "--manifest-path", manifest]);
  expect(cargoDependencyFetchArgumentsV1(manifest, { offline: true })).toEqual(["fetch", "--locked", "--manifest-path", manifest, "--offline"]);
});

test.skipIf(!sourceRoot)("the real pass projection and adoption key distinguish roots and resolution arguments", () => {
  const control = {} as never, environment = { CARGO_HOME: "/tmp/cargo-home" };
  const plan = { passes: [{ manifest, packages: [{ name: "semio-block", manifest }], target: "wasm32-wasip2", profile: "release" }] } as never;
  const rows = nativeBuildPassInputRequestsV1(plan, { cwd: sourceRoot, build: "/tmp/build", target: "/tmp/target", environment, control });
  expect(rows).toHaveLength(1); expect(rows[0]!.manifest).toBe(manifest); expect(rows[0]!.cwd).toBe(sourceRoot);
  expect(rows[0]!.arguments).toContain("--locked"); expect(rows[0]!.arguments).toContain("release");
  const consumption = { kind: "compiler", producer: "artifact", operation: "build" } as const;
  const key = adoptedCargoSelectionKeyV1(manifest, sourceRoot, rows[0]!.arguments, consumption, rows[0]!.environment);
  expect(key).not.toBe(adoptedCargoSelectionKeyV1(join(workspace, "🌎️hub/Cargo.toml"), workspace, rows[0]!.arguments, consumption, rows[0]!.environment));
  expect(key).not.toBe(adoptedCargoSelectionKeyV1(manifest, sourceRoot, [...rows[0]!.arguments, "--offline"], consumption, rows[0]!.environment));
});
