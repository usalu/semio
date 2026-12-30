import { mkdir } from "node:fs/promises";
import assert from "node:assert/strict";
import Ajv from "ajv";
const ticket = import.meta.dir;
const fixture = await Bun.file("🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧪️tests/🧾️mesh-preview-receipt.json").json();
const source = (await Bun.file("🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🎟️prepared/📤️staging/🧾️mesh-preview-receipt.rs").text()).split("/// 🪪️ Immutable gesture")[1]!.split("struct Sample")[0]!.split("\n").slice(1).join("\n");
const cases = fixture.meshKeys.map((row: { preview: string; base: string; valid: boolean }) => `(${JSON.stringify(row.preview)},${JSON.stringify(row.base)},${row.valid})`).join(",");
const rust = `
${source}
#[test]
fn preview_keys_are_disjoint() {
 for (preview,base,valid) in [${cases}] {
  let identity=PreparedMeshPreviewIdentity::new(preview,7,base,3);
  assert_eq!(identity.is_some(),valid);
  if let Some(identity)=identity {
   assert_eq!((identity.key(),identity.version(),identity.base_key(),identity.base_version()),(preview,7,base,3));
  }
 }
}
`;
const validate = new Ajv().compile({
  type: "object",
  required: ["preview", "base"],
  properties: { preview: {type:"string",pattern:"^@world-preview/.+",maxLength:256}, base: {type:"string",minLength:1,maxLength:256,not:{pattern:"^@world-preview/"}} },
});
for (const row of fixture.meshKeys) assert.equal(validate(row), row.valid);
console.log("Ajv agrees with all seven original/preview key vectors");
const out = ticket + "/🗑️generated/native-preview-keys-check";
await mkdir(ticket + "/🗑️generated", { recursive: true });
const built = Bun.spawnSync(["repo","tools","exec","--light","rustup","--","run","stable","rustc","--edition=2021","--test","-o",out,"-"],{stdin:Buffer.from(rust),stdout:"inherit",stderr:"inherit"});
if (built.exitCode !== 0) process.exit(built.exitCode);
const tested = Bun.spawnSync([out], {stdout:"inherit", stderr:"inherit"});
process.exit(tested.exitCode);
