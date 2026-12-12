const Ajv = require("ajv");
const fs = require("fs");
const crypto = require("crypto");
const path = require("path");
const base = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any";
const source = `${base}/🧬️schema/🔣️.json`;
const hashes = JSON.parse(fs.readFileSync(path.join(import.meta.dir, "🗑️generated/ifc-bcf-external-hashes.json"), "utf8"));
const sha = (text) => crypto.createHash("sha256").update(text).digest("hex");
let text = fs.readFileSync(source, "utf8");
if (sha(text) !== hashes[source].pre) throw new Error("schema preimage drift");
const old = `          "description": "Ids of the elements the issue concerns. An element that is deleted later stays named here as history."
        },
        "clash": {`;
const next = `          "description": "Ids of the elements the issue concerns. An element that is deleted later stays named here as history."
        },
        "external_ifc_selection": {
          "type": "array",
          "uniqueItems": true,
          "items": { "type": "string" },
          "description": "External IFC GlobalIds selected by an imported BCF issue without an authenticated local identity."
        },
        "external_ifc_isolate": {
          "type": "array",
          "uniqueItems": true,
          "items": { "type": "string" },
          "description": "External IFC GlobalIds isolated by an imported BCF issue without an authenticated local identity."
        },
        "clash": {`;
if (text.split(old).length !== 2) throw new Error("schema anchor mismatch");
text = text.replace(old, next);
if (sha(text) !== hashes[source].post) throw new Error("staged schema hash mismatch");
const schema = JSON.parse(text);
const model = JSON.parse(fs.readFileSync(`${base}/🧪️tests/🧫️fixtures/🚪️bcf/🏢️frame/model.json`, "utf8"));
model.issues["is-1"].external_ifc_selection = ["00nboKI_QVukttO95fV6Lp"];
model.issues["is-1"].external_ifc_isolate = ["1KUhIwKxPBVYA6cJgGyQQ7"];
const validate = new Ajv({strict:false,allErrors:true}).compile(schema);
if (!validate(model)) throw new Error(JSON.stringify(validate.errors));
model.issues["is-1"].external_ifc_selection.push("00nboKI_QVukttO95fV6Lp");
if (validate(model)) throw new Error("duplicate external GUID accepted");
console.log("Ajv validated exact staged model schema and rejected duplicate GUID");
