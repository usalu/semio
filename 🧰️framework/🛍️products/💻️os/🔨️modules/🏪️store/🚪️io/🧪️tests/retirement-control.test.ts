/** ♻️ Verifies the store's retirement control uses its declared value facade. */
import { expect, test } from "bun:test";
import { Database } from "bun:sqlite";
import { readFileSync } from "node:fs";

test("the decoder control comes from the declared value owner", () => {
  const source = readFileSync(new URL("../🦀️.rs", import.meta.url), "utf8");
  const manifest = readFileSync(new URL("../📦️packages/🦀️rust/Cargo.toml", import.meta.url), "utf8");
  const facade = readFileSync(new URL("../../../../../../🔨️modules/🌱️value/📦️packages/🦀️rust/🦀️.rs", import.meta.url), "utf8");
  const owner = readFileSync(new URL("../../../../../../🔨️modules/🌱️value/🛬️decode/🧳️owned/📦️packages/🦀️rust/🦀️.rs", import.meta.url), "utf8");
  const db = new Database(":memory:");
  try {
    const oracle = db.query("SELECT ? = ? AS owned");
    const actual = source.match(/control:\s*&mut\s+([\w:]+)::NativeRetirementDecodeControl/)?.[1];
    expect(oracle.get(actual, "semio_framework_value::native_decoding")).toEqual({ owned: 1 });
    expect(manifest).toMatch(/^semio-framework-value\s*=/m);
    expect(facade).toContain("pub use semio_framework_value_native_owned::native_decoding;");
    expect(owner).toContain("pub use semio_framework_value_native_decoding_loan::NativeRetirementDecodeControl;");
  } finally { db.close(); }
});
