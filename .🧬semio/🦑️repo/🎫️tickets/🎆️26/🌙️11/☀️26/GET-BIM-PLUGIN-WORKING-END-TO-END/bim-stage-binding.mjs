import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {createReadStream} from "node:fs";
import {open} from "node:fs/promises";
import {join,resolve} from "node:path";
import {fileURLToPath,pathToFileURL} from "node:url";
import ordinaryInventorySchema from "./bim-ordinary-inventory.schema.json" with {type:"json"};
import {provenanceInputsV1,verifyBimCompilerArtifactV1,withAcceptanceSourceCutV1} from "./bim-acceptance-runner.mjs";

export const STAGED_CONTRACTS_V1 = {
  "pw": {
    "descriptorSha256": "2e5bd71cb058b97cef505e058b81dd435157fc13d47872d0aee04463a651814a",
    "patchSha256": "e91e43479acde69109c8e89352426bb0cbc4424433bdd396edb32d0515a64bb9",
    "classes": {
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/📦️packages/🦀️rust/Cargo.toml": "data",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📄️export-sheets/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/⌨️completeness/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/💬️export-bim-1-bcf/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💬️bcf/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💬️bcf/🧪️tests/🔬️unit/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/⬜️horizontal/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏘️zoning/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏛️spatial/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏠️spaces/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧪️tests/🔭️schema4/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧪️tests/🧰️testkit/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧰️writer/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧷️wall-sweeps/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧾️context/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🪜️circulation/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🪟️curtain/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🛝️ramps/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock": "data",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏰️walls/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏰️walls/🧪️tests/🔬️unit/🦀️.rs": "test"
    }
  },
  "q0": {
    "descriptorSha256": "4ebbcba2fb418edbad8000b9107b4eb54eca26d40a42471d8ccb6a1f17eaacbc",
    "patchSha256": "23f9a81fadfbf6280e0f435cd42322fe774f8ea7f1d0e13f484681f448b87107",
    "classes": {
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/📦️packages/🦀️rust/Cargo.toml": "data",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📄️export-sheets/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/⌨️completeness/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/💬️export-bim-1-bcf/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💬️bcf/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💬️bcf/🧪️tests/🔬️unit/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/⬜️horizontal/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏘️zoning/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏛️spatial/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏠️spaces/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧪️tests/🔭️schema4/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧪️tests/🧰️testkit/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧰️writer/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧷️wall-sweeps/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧾️context/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🪜️circulation/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🪟️curtain/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🛝️ramps/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock": "data",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏰️walls/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏰️walls/🧪️tests/🔬️unit/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧱️wall-layout/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧱️wall-layout/🧪️tests/🔬️unit/🦀️.rs": "test"
    }
  },
  "qb": {
    "descriptorSha256": "202a2ee5e0936846c0976acd901af4d660d37df2baf33a476672bc5f1239680c",
    "patchSha256": "3f5fa206943d928aa58dc99cdb6d6d86fd16b782862bfdb924d57bbae24b46a3",
    "classes": {
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/📦️packages/🦀️rust/Cargo.toml": "data",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📄️export-sheets/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/⌨️completeness/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/💬️export-bim-1-bcf/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💬️bcf/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💬️bcf/🧪️tests/🔬️unit/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/⬜️horizontal/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏘️zoning/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏛️spatial/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏠️spaces/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧪️tests/🔭️schema4/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧪️tests/🧰️testkit/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧰️writer/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧷️wall-sweeps/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧾️context/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🪜️circulation/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🪟️curtain/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🛝️ramps/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock": "data",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏰️walls/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏰️walls/🧪️tests/🔬️unit/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧱️wall-layout/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧱️wall-layout/🧪️tests/🔬️unit/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧱️wall-layout/🔗️joins/🦀️.rs": "runtime"
    },
    "externalInputs": [
      {
        "path": "🧰️framework/🔨️modules/📐️geometry/🌙️bulge/🦀️.rs",
        "sha256": "b0149fbdb230671e7350685fee431c48ee1121b74cca9b2f63d4dd15e49eb1c5",
        "kind": "runtime"
      },
      {
        "path": "🧰️framework/🔨️modules/📐️geometry/🌙️bulge/🧪️tests/🔬️unit/🦀️.rs",
        "sha256": "3f0dc64f45fa089ee9fe634292f662283147c9ab339fbdf05d77237178b1992d",
        "kind": "test"
      }
    ]
  },
  "qe": {
    "descriptorSha256": "4b1f0ff4b8734040c5c2cc0d845e6fcd412f11c24d187421f37b1420b8dbed89",
    "patchSha256": "45bc00ab48abcc42cc86bb751e504d464a06c685657f448b9c526a47763e5df7",
    "classes": {
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/📦️packages/🦀️rust/Cargo.toml": "data",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📄️export-sheets/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/📤️export-model/🧪️tests/🔬️unit/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/⌨️completeness/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/💬️export-bim-1-bcf/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💬️bcf/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/💬️bcf/🧪️tests/🔬️unit/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/⬜️horizontal/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏘️zoning/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏛️spatial/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏠️spaces/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧪️tests/🔭️schema4/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧪️tests/🧰️testkit/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧰️writer/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧷️wall-sweeps/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🧾️context/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🪜️circulation/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🪟️curtain/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🛝️ramps/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/Cargo.lock": "data",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏰️walls/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🏗️ifc/🏰️walls/🧪️tests/🔬️unit/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧱️wall-layout/🦀️.rs": "runtime",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧱️wall-layout/🧪️tests/🔬️unit/🦀️.rs": "test",
      "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧱️wall-layout/🔗️joins/🦀️.rs": "runtime"
    },
    "externalInputs": [
      {
        "path": "🧰️framework/🔨️modules/📐️geometry/🌙️bulge/🦀️.rs",
        "sha256": "b0149fbdb230671e7350685fee431c48ee1121b74cca9b2f63d4dd15e49eb1c5",
        "kind": "runtime"
      },
      {
        "path": "🧰️framework/🔨️modules/📐️geometry/🌙️bulge/🧪️tests/🔬️unit/🦀️.rs",
        "sha256": "3f0dc64f45fa089ee9fe634292f662283147c9ab339fbdf05d77237178b1992d",
        "kind": "test"
      }
    ]
  }
};
STAGED_CONTRACTS_V1.qi = {...STAGED_CONTRACTS_V1.qe, descriptorSha256: "5d8492691c5d3b4430159ee85200a02b3b43ebc5fca861779f72fc6c1cf8d8a7", patchSha256: "579378d007162015baaec1dde4892f7186339c8b6e884351addb4a55573aa54c"};

STAGED_CONTRACTS_V1.ql = {...STAGED_CONTRACTS_V1.qi, descriptorSha256: "f7a2a096061d8140e8012428df86a8b678486bc9b06e707af3d6330ddcd6d092", patchSha256: "05d9ce21f5ae8dd9173058c0d9d0eefee4846c4ce5e1182c561835782e878315"};

STAGED_CONTRACTS_V1.qq = {...STAGED_CONTRACTS_V1.ql, descriptorSha256: "e54cba248509d189d2c3c99e9a1d6bbbd8f20e57f0d70a308d8c712af1e77c7d", patchSha256: "e086f3feabeafc95484c0d5b2b1a5db6fbe383010fbc32edb350c93cd99923e4"};

STAGED_CONTRACTS_V1.qt = {...STAGED_CONTRACTS_V1.qq, descriptorSha256: "e9507cf46c4941d19ab33d8c3576f6deca422789affe9a6549e2d8f9da7903ac", patchSha256: "56d1f5149f0b4198e4e471eea5f253095e1df1eec91869bd8d00b366f9185db5"};

STAGED_CONTRACTS_V1.qv = {...STAGED_CONTRACTS_V1.qt, descriptorSha256: "6fbf0a75431f195ff2ebc3e222a904cd0d6217505f5c24905f2766c03d92937a", patchSha256: "00da78e22351d4bc249e200d304d1a869c7a30dc7f858d1b9d7bd2a83934a6d0", externalInputs: STAGED_CONTRACTS_V1.qt.externalInputs.map((input, index) => ({...input, sha256: ["cfdc8c8dc5ce3d692fff5042e649861ce226924bf4005f83a5ed6399cf272904", "be5f8f38fda14983a0d25571aa31cb3dade742786dc3666b4b79f9292c01a4f2"][index]}))};

STAGED_CONTRACTS_V1.qw = {...STAGED_CONTRACTS_V1.qv, descriptorSha256: "a6ea48fa9eddba1709740c48cfad085fc243d6ca82056ea957be388f8d9136e3", patchSha256: "33ec8fc88dc9e3e153e6feba8d1dcc2228807a2b7b727f055e89a53d904de6bc", externalInputs: [...STAGED_CONTRACTS_V1.qv.externalInputs, {path: "🧰️framework/🔨️modules/📐️geometry/🔺️triangulation/🦀️.rs", sha256: "3d82c94b276e5cb59d8fd57bb3eb3b11d923b1a82aed95adb8de43de310b92df", kind: "runtime"}]};

STAGED_CONTRACTS_V1.qy = {...STAGED_CONTRACTS_V1.qw, descriptorSha256: "8d2844eb57b7dd65e027a8f0893da0e1e69d0d73432dc2073b658f8a20096c73", patchSha256: "44cc3b85613b5ae25f69a3f96c8ecf1eddefd15ccc34cbfc9f903dd42ad63127", externalInputs: [...STAGED_CONTRACTS_V1.qw.externalInputs, {path: "🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/🧺️values/🦀️.rs", sha256: "a9cba569d777c8a0f4629f7223feab12034e8f8a57804ef8490d6f1a4d8b8c9c", kind: "runtime"}, {path: "🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/🧺️values/🧪️tests/🦀️.rs", sha256: "453f9dd5b6883d5de21617cfa5cf5a8480431e1345da5d6c2c43425711540785", kind: "test"}]};

STAGED_CONTRACTS_V1.qz = {...STAGED_CONTRACTS_V1.qy, descriptorSha256: "0a59b54338af29dd8359ec5901dcb2501ce9873e3705e36651afbcf8251b20ec", patchSha256: "b7b0338bd0d05c460fe986aa881eb59009be07ef49e289103f5e02244cb43b14"};

STAGED_CONTRACTS_V1.rb = {...STAGED_CONTRACTS_V1.qz, descriptorSha256: "938a353d5ef94d400e17229de3db098e00e8b14d5827b356166897fa6e4de4ec", patchSha256: "05525b0eaf4f8313f03ada1abd2252004d8f2f7bb2a8405f92b2c61239fb0507"};

STAGED_CONTRACTS_V1.rd = {...STAGED_CONTRACTS_V1.rb, descriptorSha256: "5925b259fd7e1de368bfeb3fb62a185a149be1ba725886e87cbb32daef1b5272", patchSha256: "4082637a81d18843cefc04195646b3e653ce7195f7891e992ce8a4f6399cb8be", classes: {...STAGED_CONTRACTS_V1.rb.classes, ...{"✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🎟️original-storeys/🦀️.rs": "runtime", "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧪️tests/🔬️unit/🦀️.rs": "test", "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧱️wall-layout/🧲️attach/🦀️.rs": "runtime", "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧱️wall-layout/🧲️attach/🧪️tests/🔬️unit/🦀️.rs": "test"}}};

STAGED_CONTRACTS_V1.rf = {...STAGED_CONTRACTS_V1.rd, descriptorSha256: "f2026fc76f969c16e6348c83057400a4560da974a77e3bca42ad8a58f31002de", patchSha256: "8dd0986871985ea6164515ca46abb6af43e987e972db4d43a3e415c4e1d3c892", classes: {...STAGED_CONTRACTS_V1.rd.classes, ...{"✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧊️element-solids/🏠️roofs/🦀️.rs": "runtime"}}};

STAGED_CONTRACTS_V1.ri = {...STAGED_CONTRACTS_V1.rf, descriptorSha256: "98d350a83f11f8f54a136a1221664986fed5d9339d280af29340b4022223e0af", patchSha256: "cdf828632f45cbe8712f3d4d37928b69576ff56b133a84cdb7be58da0fe6570b", classes: {...STAGED_CONTRACTS_V1.rf.classes, ...{"✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/📡️session/🦀️.rs": "runtime", "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🦀️.rs": "runtime", "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🕸️model-graph/🧮️compute/🦀️.rs": "runtime"}}, externalInputs: [...STAGED_CONTRACTS_V1.rf.externalInputs, ...[{"path": "🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/🏁️driver/🦀️.rs", "sha256": "27d03ab3fe6b9ffa11594919c74c8abf48d73387c8ce50ea4293034261d813e5", "kind": "runtime"}, {"path": "🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/🎯️inferred-field-and-config/🦀️.rs", "sha256": "94fc13fc52e0637804362898c549e400e5227255bf363b97f3a94aa429fa275e", "kind": "runtime"}, {"path": "🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/🧪️tests/🔬️unit/📦️original-cache.rs", "sha256": "3a2ad564c3340e6d4d9faa761851d6c975b784bef365160a81a72f453a4a923b", "kind": "test"}, {"path": "🧰️framework/🛍️products/💻️os/🔨️modules/💡️inference/🧪️tests/🔬️unit/🦀️.rs", "sha256": "996dc59971126ff6845706fdcbdb8d013a787fb07d301dac36c61f371d6bbc13", "kind": "test"}]]};

STAGED_CONTRACTS_V1.rk = {...STAGED_CONTRACTS_V1.ri, descriptorSha256: "e3012c6169982160498c6b3915bf016c2a8b3239c1c903f17d4f1375e9dee9fb", patchSha256: "a0d7c9a9111993d23517bcf0199cd3b85b9dd6f4d2fabcf24394dad011934d57"};

STAGED_CONTRACTS_V1.rn = {...STAGED_CONTRACTS_V1.rk, descriptorSha256: "30c32bde21368b8c102e9927b195200019ba38457d2c358139c258e7f6d57486", patchSha256: "8c39c59e7150576b6b7fb2ad2661cd9bb4ede519b5acfdbd002d27c226152628"};

STAGED_CONTRACTS_V1.rp = {...STAGED_CONTRACTS_V1.rn, descriptorSha256: "797c4be25fc7213f867e1da6f1c46f29ad26d2cfca97832625975e2a1a7e89cd", patchSha256: "24ccf2fa8b042013e179963c1260e252c3a8faa37aa4d11c349a3fd5a865d8bd"};

STAGED_CONTRACTS_V1.rr = {...STAGED_CONTRACTS_V1.rp, descriptorSha256: "f0dbf6de463b4209084d6028398934721d8a347341890e1a14b874c040a72dad", patchSha256: "db1eb07c94dd3d79453188493eb3d914748ed918b11c253b9e82468b4d72269c"};

STAGED_CONTRACTS_V1.ry = {...STAGED_CONTRACTS_V1.rr, descriptorSha256: "ddbbc5305e27d7490acbe38c255b9df5bfedc61ccd8041080dc335ed3d1ae7dd", patchSha256: "41c9bb5457ad7d55797ce2b4bb05359d655afb0c38975007e9f287fa9694875c"};

STAGED_CONTRACTS_V1.rz = {...STAGED_CONTRACTS_V1.ry, descriptorSha256: "835eca0ea5796d788bf10d23da75db54dcd6f24c66b47a14170e026a7730e0e6", patchSha256: "98df262ba629261b968d308f5e9e4281520453359301814a0eaee9c12266249e"};

STAGED_CONTRACTS_V1.sd = {...STAGED_CONTRACTS_V1.rz, descriptorSha256: "c7b45a235d5ccc25987a99e5e9666bfb0a4d3172743ee2b7df19d6c0af3543c3", patchSha256: "31485b68f1669580e73e1a61f69a52cfd24ad5f3aeba11e7a2382d1e59626429", classes: {...STAGED_CONTRACTS_V1.rz.classes, ...{"✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧮️quantities/🦀️.rs": "runtime", "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧮️quantities/🧪️tests/🔬️unit/🦀️.rs": "test", "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🪟️opening-frames/🦀️.rs": "runtime", "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🪟️opening-frames/🧪️tests/🔬️unit/🦀️.rs": "test"}}};

const digest = bytes => createHash("sha256").update(bytes).digest("hex");
const safePath = path => typeof path === "string" && path.length>0 && !path.includes("\\") && !path.includes(":") && !path.includes("\0") && path.split("/").every(part=>part && part!=="." && part!=="..");

export function validateStageDescriptorV1(descriptorBytes,patchBytes,contract) {
  assert.equal(digest(descriptorBytes),contract.descriptorSha256,"Stage descriptor differs from reviewed contract");
  assert.equal(digest(patchBytes),contract.patchSha256,"Stage patch differs from reviewed contract");
  const stage=JSON.parse(descriptorBytes);
  assert.equal(stage.version,1);assert.equal(stage.lane,"ifc");assert.equal(stage.patch,"input.patch");assert.equal(stage.patchSha256,contract.patchSha256);
  assert.ok(Array.isArray(stage.files)&&Array.isArray(stage.inputs));
  const paths=stage.files.map(row=>row.path);assert.equal(new Set(paths).size,paths.length);assert.deepEqual([...paths].sort(),Object.keys(contract.classes).sort(),"Stage path classification is incomplete");
  for(const row of stage.files){assert.ok(safePath(row.path));assert.match(row.post,/^[a-f0-9]{64}$/u);assert.ok(["runtime","test","data"].includes(contract.classes[row.path]));}
  const inputPaths=stage.inputs.map(row=>row.path);assert.equal(new Set(inputPaths).size,inputPaths.length);
  for(const row of stage.inputs){assert.ok(safePath(row.path));assert.match(row.sha256,/^[a-f0-9]{64}$/u);assert.ok(!paths.includes(row.path));}
  const external=contract.externalInputs??[],seen=new Set([...paths,...inputPaths]);for(const row of external){assert.ok(safePath(row.path)&&!seen.has(row.path),"Invalid external input");seen.add(row.path);assert.match(row.sha256,/^[a-f0-9]{64}$/u);assert.ok(["runtime","test"].includes(row.kind));}
  return stage;
}


const ordinarySourceAuthorities = new WeakMap();
const ordinaryClasses = new Set(ordinaryInventorySchema.definitions.class.enum);

function ordinaryAuthority(contract) {
  const {inventorySha256,classesSha256,count,classes}=contract;
  assert.equal(digest(JSON.stringify(Object.entries(classes))),classesSha256,"Ordinary inventory classification differs from reviewed contract");
  return {inventorySha256,classesSha256,count};
}

export function validateOrdinaryInventoryV1(bytes,contract) {
  const authority=ordinaryAuthority(contract);
  assert.equal(digest(bytes),authority.inventorySha256,"Ordinary inventory differs from reviewed contract");
  const rows=JSON.parse(bytes);
  assert.ok(Array.isArray(rows)&&rows.length>0&&rows.length===authority.count,"Ordinary inventory count differs from reviewed contract");
  const seen=new Set(), files=rows.map(row=>{
    assert.ok(Array.isArray(row)&&row.length===ordinaryInventorySchema.items.minItems,"Invalid ordinary inventory row");
    const [path,pre,post,review]=row;
    assert.ok(safePath(path)&&!seen.has(path),"Invalid or duplicate ordinary inventory path");
    assert.match(pre,/^[a-f0-9]{64}$/u);
    assert.match(post,/^[a-f0-9]{64}$/u);
    assert.ok(typeof review==="string"&&review.length>0,"Invalid ordinary inventory review");
    assert.ok(Object.hasOwn(contract.classes,path)&&ordinaryClasses.has(contract.classes[path]),"Unclassified ordinary inventory path");
    seen.add(path);
    return Object.freeze({path,pre,post,review});
  });
  assert.equal(seen.size,Object.keys(contract.classes).length,"Ordinary inventory path classification is incomplete");
  const stage=Object.freeze({files:Object.freeze(files),inputs:Object.freeze([])});
  ordinarySourceAuthorities.set(stage,authority);
  return stage;
}

export function checkOrdinaryStageSourceOnlyV1(stage,contract,source) {
  assert.deepEqual(ordinarySourceAuthorities.get(stage),ordinaryAuthority(contract),"Validated ordinary source inventory required");
  for(const {path,post} of stage.files)assert.equal(source.get(path),post,"Staged source postimage differs: "+path);
}

export function checkStageSourceOnlyV1(stage,classes,source,external=[]) {
  for(const row of stage.files){assert.ok(["runtime","test","data"].includes(classes[row.path]),"Unclassified staged path");assert.equal(source.get(row.path),row.post,"Staged source postimage differs: "+row.path);}
  for(const row of stage.inputs)assert.equal(source.get(row.path),row.sha256,"Staged input differs: "+row.path);
  for(const row of external)assert.equal(source.get(row.path),row.sha256,"External source differs: "+row.path);
}

export function checkStageSourceRowsV1(stage,classes,source,compiler,external=[]) {
  checkStageSourceOnlyV1(stage,classes,source,external);
  for(const row of stage.files)if(classes[row.path]==="runtime"){const observed=compiler.get(row.path);assert.ok(observed instanceof Set && observed.size===1 && observed.has(row.post),"Compiler input differs: "+row.path);}
  for(const row of external)if(row.kind==="runtime"){const observed=compiler.get(row.path);assert.ok(observed instanceof Set && observed.size===1 && observed.has(row.sha256),"External compiler input differs: "+row.path);}
}

async function readBounded(path,maximum){
  const file=await open(path,"r");try{const info=await file.stat();assert.ok(info.isFile()&&info.size<=maximum,"Stage control exceeds its bound");const bytes=Buffer.alloc(maximum+1);let at=0;while(at<bytes.length){const read=await file.read(bytes,at,bytes.length-at,null);if(read.bytesRead===0)break;at+=read.bytesRead;}assert.ok(at<=maximum,"Stage control exceeds its bound");return bytes.subarray(0,at);}finally{await file.close();}
}

async function fileDigest(path,signal){const hash=createHash("sha256");for await(const chunk of createReadStream(path)){signal.throwIfAborted();hash.update(chunk);}return hash.digest("hex");}

export async function withReviewedStageSourceV1(name,workspace,sourceRoot,cut,signal,hold,body){
  assert.ok(Object.hasOwn(STAGED_CONTRACTS_V1,name),"Unknown reviewed stage");const contract=STAGED_CONTRACTS_V1[name];
  const folder=fileURLToPath(new URL("./🗑️generated/"+name+"/",import.meta.url));
  const stage=validateStageDescriptorV1(await readBounded(join(folder,"patch-stage.json"),65536),await readBounded(join(folder,"input.patch"),1048576),contract);
  return withAcceptanceSourceCutV1(workspace,sourceRoot,cut,signal,hold,async()=>{
    const external=contract.externalInputs??[];
    const source=new Map();for(const path of [...stage.files.map(row=>row.path),...stage.inputs.map(row=>row.path),...external.map(row=>row.path)])source.set(path,await fileDigest(resolve(sourceRoot,path),signal));
    checkStageSourceOnlyV1(stage,contract.classes,source,external);
    const runtime=[...stage.files.filter(row=>contract.classes[row.path]==="runtime").map(row=>row.path),...external.filter(row=>row.kind==="runtime").map(row=>row.path)];
    return body({name,descriptorSha256:contract.descriptorSha256,patchSha256:contract.patchSha256,sourceRows:source.size,runtime},stage,contract.classes,source,external);
  });
}

export async function withOwnedReviewedStageSourceV1(name,workspace,sourceRoot,cut,signal,body){
  assert.ok(Object.hasOwn(STAGED_CONTRACTS_V1,name),"Unknown reviewed stage");
  const checkout=await import(pathToFileURL(resolve(workspace,"🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts")).href);
  return withReviewedStageSourceV1(name,workspace,sourceRoot,cut,signal,checkout.withExistingCheckoutSnapshotV1,body);
}

export async function verifyReviewedStageV1(name,workspace,sourceRoot,cut,compiler,componentSha,signal,hold){
  return withReviewedStageSourceV1(name,workspace,sourceRoot,cut,signal,hold,async(info,stage,classes,source,external)=>{
    verifyBimCompilerArtifactV1(compiler,componentSha);
    const compilerInputs=provenanceInputsV1(compiler,sourceRoot,info.runtime);
    checkStageSourceRowsV1(stage,classes,source,compilerInputs,external);
    return {name,descriptorSha256:info.descriptorSha256,patchSha256:info.patchSha256,sourceRows:info.sourceRows,compilerInputs:info.runtime.length};
  });
}
