import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const [candidate, expectedInventory, option] = Bun.argv.slice(2);
if (option !== undefined && option !== "--adapter") throw Error("Unknown harness mode");
const withAdapter = option === "--adapter";
if (!candidate || !/^[a-z][a-z0-9-]*$/.test(candidate) || !/^[a-f0-9]{64}$/.test(expectedInventory ?? "")) throw Error("Expected candidate and inventory SHA-256");
const generated = join(import.meta.dir, "🗑️generated");
const source = join(generated, candidate);
const digest = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const inventory = readFileSync(join(source, "inventory.json"));
if (digest(inventory) !== expectedInventory) throw Error("Candidate inventory changed");
const paths = JSON.parse(inventory.toString("utf8")) as [string, string | null, string, string][];
function pinned(path: string, exactLive?: string) {
  const postimage = exactLive ?? paths.find(row => row[0] === path)?.[2];
  const bytes = readFileSync(exactLive ? path : join(source, "tree", path));
  if (digest(bytes) !== postimage) throw Error("Source hash mismatch: " + path);
  return bytes.toString("utf8");
}

function before(text: string, marker: string) {
  const at = text.indexOf(marker);
  if (at < 0 || at !== text.lastIndexOf(marker)) throw Error("Missing unique boundary: " + marker);
  return text.slice(0, at);
}

function stdDerives(text: string) {
  return text.replace(/^[ \t]*#\[(?:canonical_json|value|artifact_schema|state)\([^\r\n]*\)\]\r?\n/gm, "")
    .replace(/^[ \t]*#\[derive\(semio_framework_value::RetireOwned\)\]\r?\n/gm, "")
    .replace(/,\s*(?:value_derive::(?:ToValue|FromValue)|ArtifactSchema|semio_framework_value::(?:NativeReceive|CanonicalJsonTree|RetireOwned|RetainedClone))\b/g, "");
}

const stdio = "✏️s/🔌️plugins/🗄️stdio";
const part21 = stdio + "/📇️registry/🧬️contract/📐️part21";
const ifc2x3 = stdio + "/🗿️artifacts/🏗️ifc/🏅️standards/🔖️2x3/🪆️subsets/🧱️base";
const values = stdDerives(pinned(part21 + "/🔢️values/🦀️.rs"));
const model = stdDerives(before(pinned(part21 + "/📄️document-model/🦀️.rs"), "/// 🧷️ Unsupported escapes"));
const writer = stdDerives(before(pinned(part21 + "/✍️writer/🦀️.rs"), "#[cfg(test)]\nmod escape_cursor_tests"));
const snapshot = stdDerives(pinned(ifc2x3 + "/🧬️schema/📸️snapshot/🦀️.rs", "098615bdac5b0282fe54c2b1c3007c9b5547d5663b72df03f9480e70fe004c79"))
  .replace(/^use framework_schema::ArtifactSchema;\r?\n/m, "")
  .replace("use semio_s_artifact_stdio_contract::part21::", "use crate::part21::");
const boundary = pinned(ifc2x3 + "/🚪️io/⚖️boundary/🦀️.rs")
  .replaceAll("semio_s_artifact_stdio_contract::part21::", "crate::part21::")
  .replaceAll("use semio_s_artifact_stdio_ifc_2x3_base_model::standards::v2x3::subsets::base::schema::snapshot::", "use crate::snapshot::");
const provider = pinned(ifc2x3 + "/🚪️io/🦀️.rs");
const options = provider.match(/pub const IFC2X3_DOCUMENT_WRITE_OPTIONS: Part21WriteOptions = Part21WriteOptions \{[^}]+\};/)?.[0];
if (!options) throw Error("Missing actual provider options");

let readModule = "";
let ioCodec = options;
let adapterModules = "";
if (withAdapter) {
  const lexerPath = part21 + "/🔤️lexer-and-parse";
  const alphaPath = lexerPath + "/alphabets";
  const lexer = pinned(lexerPath + "/🦀️.rs", "51bd7c2aedb411e16ad6bcffb698849fdcc33fdebe3fe34286cdecb22c4562bd");
  const alpha = pinned(alphaPath + "/🦀️.rs", "b1f750c52ee34295075400b355da53e12d4b34f13e9e7a1dca6802fb42d6ea7a");
  const alphaData = pinned(alphaPath + "/data.rs", "dc40132f56f407601cb40d0c8366222498ccce47de168a9b48969601a4abe038");
  const alphaModule = before(alpha, "#[cfg(test)]").replace('#[path = "data.rs"]\nmod data;', "mod data {\n" + alphaData + "\n}");
  readModule = "mod lexer {\n" +
    lexer.replace('#[path = "alphabets/🦀️.rs"]\nmod alphabets;', "mod alphabets {\n" + alphaModule + "\n}") +
    "\n}\npub use lexer::*;";
  const codecStart = "//#region 🔖️Codec";
  if (!provider.includes(codecStart)) throw Error("Missing stdio codec boundary");
  ioCodec = 'use crate::part21::{parse_part21_with_comments, write_part21_with, Part21Document};\n' +
    'use crate::snapshot::{Ifc2x3EdmPreamble, Ifc2x3Snapshot, STDIO_IFC2X3_DOCUMENT_SCHEMA};\n' +
    'pub use exchange_boundary::*;\n' +
    before(provider.slice(provider.indexOf(codecStart)), "//#region 🎹️DerivedComposition");
  const contract = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧱️codec";
  const route = contract + "/🏭️stdio-2x3";
  function remap(text: string) {
    return text.replaceAll("semio_s_artifact_stdio_contract::part21::", "crate::part21::")
      .replaceAll("semio_s_artifact_stdio_ifc_2x3_base::standards::v2x3::subsets::base::io::", "crate::io::")
      .replaceAll("semio_s_artifact_bim_model_schema::standards::v1::subsets::any::io::export::ifc::codec::", "crate::bim_codec::")
      .replaceAll("semio_s_artifact_bim_model_ifc_2x3_stdio::", "crate::bim_provider::");
  }
  adapterModules = "mod bim_codec {\n" + remap(pinned(contract + "/🦀️.rs")) +
    "\n}\nmod bim_provider {\n" + remap(pinned(route + "/🦀️.rs")) +
    "\n}\n#[cfg(test)]\nmod bim_provider_tests {\n" + remap(pinned(route + "/🧪️tests/🔬️unit/🦀️.rs")) + "\n}\n" + readFileSync(join(import.meta.dir, "ifc2x3-provider-custody.rs.in"), "utf8");
}

const workspace = join(generated, "part21-values-standalone");
mkdirSync(workspace, { recursive: true });
const out = join(workspace, candidate + (withAdapter ? "-adapter.rs" : "-frontier.rs"));
writeFileSync(out, `#![allow(dead_code)]
mod part21 {
    use std::fmt;
    use std::fmt::Write as _;
    mod values {
${values}
    }
    pub use values::*;
    mod document_model {
${model}
    }
    pub use document_model::*;
    mod writer {
${writer}
    }
    pub use writer::*;
${readModule}
}
mod snapshot {
${snapshot}
}
mod io {
    use crate::part21::Part21WriteOptions;
${ioCodec}
    mod exchange_boundary {
${boundary}
    }
${readFileSync(join(import.meta.dir, "ifc2x3-frontier-emission.rs.in"), "utf8")}
}
${adapterModules}
`);
console.log(out);
