import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";

test("tagged operation macro resolves its public store helper",()=>{
 const store=readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🦀️.rs","utf8");
 const lifted=readFileSync("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📬️publication/📥️lifted/🧵️operation-wire/🦀️.rs","utf8");
 const kernel=readFileSync("🧰️framework/🛍️products/💻️os/📦️packages/🦀️rust/🦀️.rs","utf8");
 expect(kernel).toContain("$crate::os_store::tagged_pack_source(operation, &TAGS)");
 expect(lifted).toMatch(/pub use original_receiving::\{[^}]*\btagged_pack_source\b[^}]*\}/u);
 expect(store).toMatch(/pub use prepared_operation_wire::\{[^}]*\btagged_pack_source\b[^}]*\}/u);
});
