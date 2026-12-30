import { mkdir } from "node:fs/promises";
const ticket = import.meta.dir;
const source = await Bun.file("🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🕸️mesh/🦀️.rs").text();
const name = source.indexOf("struct MeshGpuKey {");
const start = source.lastIndexOf("#[derive", name);
const end = source.indexOf("#[derive(Default)]\npub struct MeshGpuTable", name);
if (start < 0 || end < 0) throw Error("missing the exact mesh registry source");
const constants = source.split("\n").filter((line) => /^(?:pub )?const (MESH_GPU_TABLE_CAPACITY|MESH_GPU_ACCEPTED_PREVIEW_CAPACITY|MESH_GPU_KEY_BYTES):/.test(line)).join("\n");
const tests = await Bun.file("🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/🖍️draw/🕸️mesh/🧪️tests/🔬️unit/🦀️.rs").text();
const marker="#[test]\nfn preview_registry_retains_only_accepted_generations_and_one_staged_generation";
const regression = tests.slice(tests.indexOf(marker));
if (!regression.startsWith(marker)) throw Error("preview registry regression missing");
const extra = `
#[test]
fn original_registry_capacity_is_preserved() {
 let ordinary = FixedMeshGpuRegistry::<usize>::default();
 let preview = FixedMeshGpuRegistry::<usize,{MESH_GPU_ACCEPTED_PREVIEW_CAPACITY+1}>::default();
 assert_eq!(ordinary.slots.len(),256);
 assert_eq!(preview.slots.len(),3);
}
`;
const out = ticket + "/🗑️generated/native-preview-registry-check";
await mkdir(ticket + "/🗑️generated", { recursive: true });
const code = constants+"\n"+source.slice(start,end)+"\n"+regression+"\n"+extra;
const status = Bun.spawnSync(["repo","tools","exec","--light","rustup","--","run","stable","rustc","--edition=2021","--test","-o",out,"-"],{stdin:Buffer.from(code),stdout:"inherit",stderr:"inherit"});
if (status.exitCode !== 0) process.exit(status.exitCode);
process.exit(Bun.spawnSync([out],{stdout:"inherit",stderr:"inherit"}).exitCode);
