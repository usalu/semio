#!/usr/bin/env repo
/** 🧪️ Checks the freshness rule of the DWG wasm: an edited library source or library manifest part is stale, an edited cargo test or test path is fresh; `repo ./freshness.ts [--record]` (record writes the digest beside the existing module). */
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync, appendFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import assert from "node:assert/strict";
import { digestPath, sourceDigest } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🖊️dwg/📦️packages/🦀️rust/🔏️digest/🟦️.ts";
import { upToDate } from "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🧪️tests/🧰️support/🧰️.ts";

const crate = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🖊️dwg/📦️packages/🦀️rust";
const wasm = "/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/📤️export/🖊️dwg/staffage_dwg.wasm";
if (process.argv.includes("--record")) {
  writeFileSync(digestPath(wasm), sourceDigest(crate) + "\n");
  console.log("recorded", sourceDigest(crate));
}
const work = mkdtempSync(join(tmpdir(), "dwg-fresh-"));
try {
  const copy = join(work, "crate");
  cpSync(crate, copy, { recursive: true, filter: (from) => !from.endsWith("target") });
  const module = join(work, "m.wasm");
  writeFileSync(module, "x");
  writeFileSync(digestPath(module), sourceDigest(copy) + "\n");
  assert.ok(upToDate(module, copy), "unchanged is fresh");
  appendFileSync(join(copy, "🧪️cargo/🖊️dwg-format.rs"), "\n// edit\n");
  assert.ok(upToDate(module, copy), "edited cargo test stays fresh");
  const manifest = readFileSync(join(copy, "Cargo.toml"), "utf8");
  writeFileSync(join(copy, "Cargo.toml"), manifest.replace("../../../../../🧪️tests/x", "x").replace('path = "🧪️cargo/🖊️dwg-reopen.rs"', 'path = "elsewhere/🖊️dwg-reopen.rs"').replace('ezdwg-core = "0.19.2"', 'ezdwg-core = "0.20.0"'));
  assert.ok(upToDate(module, copy), "edited test path and dev dependency stay fresh");
  writeFileSync(join(copy, "Cargo.toml"), manifest.replace('edition = "2021"', 'edition = "2024"'));
  assert.ok(!upToDate(module, copy), "edited package part is stale");
  writeFileSync(join(copy, "Cargo.toml"), manifest);
  assert.ok(upToDate(module, copy), "restored is fresh");
  appendFileSync(join(copy, "🦀️.rs"), "\n// edit\n");
  assert.ok(!upToDate(module, copy), "edited library source is stale");
  console.log("freshness rule holds");
  console.log("real module fresh:", upToDate(wasm));
} finally {
  rmSync(work, { recursive: true, force: true });
}
