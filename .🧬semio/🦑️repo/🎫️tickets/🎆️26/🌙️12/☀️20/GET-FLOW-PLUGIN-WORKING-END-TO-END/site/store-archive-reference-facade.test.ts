import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

const fixture = JSON.parse(readFileSync(new URL("./store-archive-reference-facade.json", import.meta.url), "utf8")) as { package:string;lib:string;facade:string;type:string;store:string };
const io = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🚪️io";
const spr = "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr";
const replication = "🧰️framework/🔨️modules/📡️replication";

test("store references the same authored ByteReference through its declared SPR facade", () => {
  const store = readFileSync(io + "/🦀️.rs", "utf8");
  const deps = Bun.TOML.parse(readFileSync(io + "/📦️packages/🦀️rust/Cargo.toml", "utf8")) as any;
  const rep = Bun.TOML.parse(readFileSync(replication + "/📦️packages/🦀️rust/Cargo.toml", "utf8")) as any;
  const facade = readFileSync(spr + "/🦀️.rs", "utf8");
  const db = new Database(":memory:");
  expect((db.query("select ?1 = ?2 as same").get(rep.lib.name, fixture.lib) as {same:number}).same).toBe(1);
  expect(rep.package.name).toBe(fixture.package);
  expect(deps.dependencies[fixture.facade]).toBeDefined();
  expect(facade).toContain("pub use protocol::{BlobReference, ByteReference, ImageReference, StoredReference");
  expect(store).toContain("archive_byte_references(&self, _output: &mut [semio_os_spr::ByteReference]");
  const members = "🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/👥️space-member";
  const memberDeps = Bun.TOML.parse(readFileSync(members + "/📦️packages/🦀️rust/Cargo.toml", "utf8")) as any;
  const trait = readFileSync(members + "/📥️lifted/🏪️store/👥️space-member-trait/🦀️.rs", "utf8");
  const implementation = readFileSync(members + "/📥️lifted/🏪️store/🏪️space-member-for-artifact-store/🦀️.rs", "utf8");
  const macro = readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎲️space-members-macro/🦀️.rs", "utf8");
  const mount = readFileSync("🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/📥️mounts/🌱️wp1-leaves/🦀️.rs", "utf8");
  expect(memberDeps.dependencies[fixture.facade]).toBeDefined();
  expect(trait).toContain("_output: &mut [semio_os_spr::ByteReference]");
  expect(implementation).toContain("output: &mut [semio_os_spr::ByteReference]");
  expect(implementation).toContain("read.get::<P>()?.archive_byte_references(output, admit)?");
  expect(macro).toContain("output: &mut [$crate::os_spr::ByteReference]");
  expect(macro).toContain("$crate::os_store::SpaceMember::archive_byte_references_for_read");
  expect(mount).toContain("pub use semio_os_spr::*");
  db.close();
});
