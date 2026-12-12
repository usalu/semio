import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {existsSync,mkdtempSync,readFileSync,renameSync,rmSync,writeFileSync} from "node:fs";
import {dirname,join,relative,resolve,sep} from "node:path";

const root = process.cwd();
const {applyToolingPatchImagesV1} = await import(resolve(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🩹️patch/🟦️.ts"));
const generated = join(import.meta.dir, "🗑️generated");
const source = join(generated, "pi");
const target = join(generated, "pk");
const sha = (value: string | Buffer | Uint8Array) => createHash("sha256").update(value).digest("hex");
const expectedPatch = "5c6a72e06a70e59f3b38add255190e05edd82f109e09e705a37003a449af6800";
const descriptor = JSON.parse(readFileSync(join(source, "patch-stage.json"), "utf8")) as {
  version: 1;
  lane: string;
  patch: string;
  patchSha256: string;
  files: {path: string; pre: string; post: string}[];
};
const patch = readFileSync(join(source, descriptor.patch), "utf8");
assert.equal(descriptor.version, 1);
assert.equal(sha(patch), expectedPatch);
assert.equal(descriptor.patchSha256, expectedPatch);
const before = new Map(descriptor.files.map(row => {
  const bytes = readFileSync(resolve(root, row.path));
  assert.equal(sha(bytes), row.pre, row.path);
  return [row.path, bytes];
}));
const previous = applyToolingPatchImagesV1(before, patch);
assert.equal(previous.size, 24);
for (const row of descriptor.files) assert.equal(sha(previous.get(row.path)!), row.post, row.path);

const kit = descriptor.files.find(row => row.path.endsWith("🧪️tests/🧰️testkit/🦀️.rs"))!.path;
const productHouse = "../../../../../🖼️assets/🏡️house/📸️snapshot.json";
const assetPath = resolve(root, dirname(kit), productHouse);
const assetBytes = readFileSync(assetPath);
const houseSha = sha(assetBytes);
assert.equal(houseSha, "739888a95a3e846ebf2c05f64c93d4daf098527bfcff26eb01f72a4d69c15a7b");
const assetPin = {path: relative(root, assetPath).split(sep).join("/"), sha256: houseSha};
const authored = JSON.parse(assetBytes.toString("utf8"));
const issue = authored.issues["is-1"];
assert.deepEqual(issue.elements, ["sr-main","w-b-south"]);
assert.deepEqual(issue.viewpoint.isolate, issue.elements);
assert.equal(authored.stairs["sr-main"].name, "Main Stair");
assert.equal(authored.walls["w-b-south"].name, "Basement South");

const oldKit = Buffer.from(previous.get(kit)!).toString("utf8");
assert.ok(oldKit.endsWith("\n}\n}\n"));
assert.ok(oldKit.includes("mod identity_parity_tests"));
const regression = `
#[test]
fn product_house_bcf_selects_the_emitted_ifc4_stair_and_wall() {
    use crate::standards::v1::subsets::any::io::export::ifc::model_to_artifact;
    use semio_s_artifact_bim_model_authored::standards::v1::subsets::any::io::bcf::read_document;
    use super::{from_json_str, JsonMemberPolicy, ModelSnapshot};

    let model: ModelSnapshot = from_json_str(
        include_str!("${productHouse}"),
        JsonMemberPolicy::Reject,
    ).expect("the shipped House model decodes");
    let issue = model.issues.get("is-1").expect("the authored headroom issue");
    assert_eq!(issue.elements, ["sr-main", "w-b-south"]);
    assert_eq!(issue.viewpoint.as_ref().expect("the headroom viewpoint").isolate, issue.elements);

    let artifact = model_to_artifact(Schema::Ifc4, &model).expect("IFC4 export of the shipped House");
    let document = codec::decode_ifc4(artifact.bytes()).expect("decode the actual IFC4 bytes");
    let expected = [
        (&["IFCSTAIR"][..], "Main Stair", "sr-main"),
        (&["IFCWALL", "IFCWALLSTANDARDCASE"][..], "Basement South", "w-b-south"),
    ].map(|(entities, name, key)| {
        let guids: Vec<_> = entities.iter().copied()
            .flat_map(|entity| rows(&document, entity))
            .filter(|(_, args)| string(args, 2).as_deref() == Some(name))
            .map(|(_, args)| string(args, 0).expect("emitted IFC GlobalId"))
            .collect();
        assert_eq!(guids.len(), 1, "{name} must be a unique emitted IFC root");
        assert_eq!(artifact.authored_guids().get(key), guids.first());
        guids.into_iter().next().unwrap()
    });
    let bcf = artifact.export_bcf(&model).expect("BCF emitted from the same IFC artifact");
    let bcf = read_document(&bcf).expect("decode the actual BCF archive");
    let topic = bcf.topics.iter().find(|topic| topic.title == issue.title).expect("the emitted headroom issue");
    assert_eq!(topic.viewpoints.len(), 1);
    let viewpoint = &topic.viewpoints[0];
    assert_eq!(viewpoint.selection.as_slice(), expected.as_slice());
    assert_eq!(viewpoint.exceptions.as_slice(), expected.as_slice());
}
`;
const nextKit = oldKit.slice(0, -2) + regression + "}\n";
const preimage = before.get(kit)!.toString("utf8");
assert.ok(preimage.endsWith("\n"));
const original = preimage.slice(0, -1).split("\n");
const next = nextKit.slice(0, -1).split("\n");
const header = `diff --git a/${kit} b/${kit}\n`;
const sections = patch.split(/(?=^diff --git )/mu).filter(Boolean);
assert.equal(sections.filter(section => section.startsWith(header)).length, 1);
const result = sections.map(section => section.startsWith(header)
  ? header + `--- a/${kit}\n+++ b/${kit}\n@@ -1,${original.length} +1,${next.length} @@\n`
    + original.map(line => "-" + line + "\n").join("") + next.map(line => "+" + line + "\n").join("")
  : section).join("");
const files = descriptor.files.map(row => row.path === kit ? {...row, post: sha(nextKit)} : row);
const verified = applyToolingPatchImagesV1(before, result);
assert.equal(verified.size, files.length);
for (const row of files) assert.equal(sha(verified.get(row.path)!), row.post, row.path);

const nextDescriptor = JSON.stringify({...descriptor, patchSha256: sha(result), files, inputs: [assetPin]}, null, 2) + "\n";
if (existsSync(target)) {
  assert.equal(readFileSync(join(target, "input.patch"), "utf8"), result);
  assert.equal(readFileSync(join(target, "patch-stage.json"), "utf8"), nextDescriptor);
} else {
  const pending = mkdtempSync(join(generated, "pk-"));
  try {
    writeFileSync(join(pending, "input.patch"), result);
    writeFileSync(join(pending, "patch-stage.json"), nextDescriptor);
    renameSync(pending, target);
  } finally { rmSync(pending, {recursive: true, force: true}); }
}
console.log(JSON.stringify({files: files.length, changedTestFiles: 1, patchSha256: sha(result), descriptorSha256: sha(nextDescriptor), input: assetPin}));
