/** 🧪 Creates neutral Cargo fixtures for an independent component workspace. */
import { mkdir, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";

const root = join(import.meta.dir,"🗑️generated","wb");
const packageMetadata = 'version = "0.1.0"\nedition = "2021"\n';
const rootFiles: Record<string, string> = {
  "Cargo.toml": '[workspace]\nresolver = "2"\nmembers = ["sibling/missing"]\nexclude = ["forms"]\n\n[workspace.package]\n' + packageMetadata,
  "forms/Cargo.toml": '[workspace]\nresolver = "2"\nmembers = ["host", "guest"]\n\n[workspace.package]\n' + packageMetadata,
  "forms/host/Cargo.toml": '[package]\nname = "forms-boundary-host"\nversion.workspace = true\nedition.workspace = true\n',
  "forms/host/src/lib.rs": 'pub fn value() -> u32 { 42 }\n',
  "forms/guest/Cargo.toml": '[package]\nname = "forms-boundary-guest"\nversion.workspace = true\nedition.workspace = true\n\n[dependencies]\nforms-boundary-host = { path = "../host" }\n',
  "forms/guest/src/lib.rs": 'pub fn value() -> u32 { forms_boundary_host::value() }\n',
};
for (const [file, text] of Object.entries(rootFiles)) {
  const full = join(root,file);
  await mkdir(dirname(full),{recursive:true});
  await writeFile(full,text);
}
console.log(root);
