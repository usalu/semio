import { expect, test } from "bun:test";
import { parse } from "@iarna/toml";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { parseComponentSourceOwnerV1 } from "../🟦️.ts";

test("authored PDF factory components admit the owner role", () => {
  const root = process.cwd();
  const owner = resolve(root, "🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📘️pdf/🧩️component/📦️packages/🦀️rust/Cargo.toml");
  const metadata = (parse(readFileSync(owner, "utf8")) as any).package.metadata.semio;
  expect(metadata["factory-shards"]).toHaveLength(3);
  for (const shard of metadata["factory-shards"]) {
    const path = resolve(root, shard.manifest);
    const manifest = (parse(readFileSync(path, "utf8")) as any).package;
    const source = parseComponentSourceOwnerV1(path, root);
    expect(manifest.name).toBe(shard.package);
    expect(manifest.metadata.semio["component-kind"]).toBe("plugin");
    expect(source).toMatchObject({ packageName: shard.package, packageId: manifest.metadata.component.package, role: "plugin" });
  }
});
