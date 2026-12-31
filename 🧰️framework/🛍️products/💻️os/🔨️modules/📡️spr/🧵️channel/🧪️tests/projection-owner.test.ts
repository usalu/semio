/** 📸️ Checks the projection wire's independent Rust source boundary. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

test("the channel publishes the same wire through its owned projection crate", () => {
  const channel = new URL("../", import.meta.url);
  const manifestPath = fileURLToPath(new URL("📦️packages/🦀️rust/Cargo.toml", channel));
  const manifest = Bun.TOML.parse(readFileSync(manifestPath, "utf8")) as any;
  const dependency = manifest.dependencies["semio-os-channel-projection"];
  expect(dependency?.path).toBeDefined();
  const ownerPath = resolve(dirname(manifestPath), dependency.path, "Cargo.toml");
  const owner = Bun.TOML.parse(readFileSync(ownerPath, "utf8")) as any;
  using db = new Database(":memory:");
  expect(db.query("SELECT ? = ? AS owned").get(owner.package.name, "semio-os-channel-projection")).toEqual({ owned: 1 });
  expect(resolve(dirname(ownerPath), owner.lib.path)).toBe(fileURLToPath(new URL("📸️projection/🦀️.rs", channel)));
  expect(readFileSync(new URL("🦀️.rs", channel), "utf8")).toContain("pub use semio_os_channel_projection as projection;");
  const member = "🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📸️projection/📦️packages/🦀️rust";
  const framework = Bun.TOML.parse(readFileSync(new URL("../../../../../../Cargo.toml", import.meta.url), "utf8")) as any;
  const workspace = Bun.TOML.parse(readFileSync(new URL("../../../../../../../Cargo.toml", import.meta.url), "utf8")) as any;
  expect(framework.workspace.exclude.filter((value: string) => value === member)).toHaveLength(1);
  expect(workspace.workspace.members.filter((value: string) => value === `🧰️framework/${member}`)).toHaveLength(1);
});
