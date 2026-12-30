import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, mkdir, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { dirname, join, relative, sep } from "node:path";

const generated = join(import.meta.dirname, "🗑️generated");
const stage = process.argv[2] ?? "kz";
assert(stage === "kz" || stage === "lb" || stage === "ld" || stage === "lf" || stage === "lh" || stage === "ln" || stage === "lo" || stage === "lr");
const stages = stage === "lr" ? [
  ["lo", "14e16313d575bee46f534ffde675b05829c5a8a3ffdd6d7c33599c670e429df8"],
  ["lq", "011ef15781e26460176b904f74d3e1927001a3bb2f3382b8288e34e9d1c34b21"],
] as const : (stage === "ln" || stage === "lo") ? [
  ["lh", "a5bf5b6e8aba415c3f5c08d87a7ed4d69a344489278e79252176957818a30b4b"],
  ["lm", "a78c4c62930ecb3be69262c78da351941b255732151ac9c8c6eeffda362822fc"],
] as const : stage === "lh" ? [
  ["ld", "dc4633d2782fd5c8e35d8ef87caa801cc4685ade875fc7e42da278678948e6af"],
  ["lg", "30c48a35a73a0caa2e8c77a8039261ff4d0afffb4dde8d0bbb2be6e757bc051c"],
  ["li", "84e7dee98faace1a1b2e5d59b4062a77e321db5955922a1262eedd7ad3abd96a"],
] as const : stage === "lf" ? [
  ["ld", "dc4633d2782fd5c8e35d8ef87caa801cc4685ade875fc7e42da278678948e6af"],
  ["le", "622b0ec3a3380c95ebeb850aea467811f409355af1222ebd1bbc272c9f7ac217"],
] as const : stage === "ld" ? [
  ["lb", "25ff97ae9a79030e8e113e78580cb21f49d7388e4b55260482abb249d38658cc"],
  ["lc", "031f0e7f8f94aed742ec832d0baa09c5e82179e571bdb51752661c7832a95278"],
] as const : stage === "lb" ? [
  ["kz", "773ab9fc761004dc973b6ba5a1bded74caac2bd1d0d53e24b8204e566e1f53ef"],
  ["ky", "e642cdb8b3518a763612538599c83504dfca8c5c9545ddcfc546f969f313f33d"],
] as const : [
  ["kt", "c68e87b4a573d3a763f782fb0b2f9f23a88659556a91d0ca06fc04019a695dc8"],
  ["kv", "b20fde69ac1f6e235e744e143e10c0b7d6378f73ead8e35260346b7400c97f26"],
  ["kw", "1b4d5ec2745f74fc5488a7164e19cb05fc290024e4112e86dc16cbb8a8a15370"],
] as const;
const devSite = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️site";
const distribution = "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution";
const session = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session";
const plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin";
const proof = plugin + "/📦️model/📸️local-site-proof";
const replacements = new Map<string,string[]>(stage === "lh" ? [
  [proof + "/🟦️.ts", ["d030ee08c8679ae3aa03e62c49634b2cb91d73467278051f365656c4b22fe465", "d3fa7112844b52211746bcfd5177ce55868e179207c27e41e457e72f1c577ff6"]],
  [distribution + "/🔐️output/🟦️.ts", ["8df145f2bab8a7bf6c7284904422cb8b1d40213d6138a2b1155d4089af342951", "c1e964749fad0a9a0a6abdcf59aac75d7783023c2e5e550d629fec36cd15fd38"]],
  [devSite + "/🧪️tests/held.json", Array(2).fill("888720e1aa5413521b3058065b006c74f777d9bafe40ac99c57ba7b36a3a4292")],
  [devSite + "/🧪️tests/held.test.ts", ["31f5cba212b3c62668918ff150bd43be561e8056690749c15e951893178155a3", "47ff03ac60defb1b3e78bcb24fb6cb57622509e081e7b95ea04f2393c7577d09"]],
] : (stage === "lf" || stage === "lr" || (stage === "ln" || stage === "lo")) ? [] : stage === "ld" ? [
  [distribution + "/📜️script.ts", ["269686b811a5ace353acb5c156cc920d5d0de3813c7ca33e4510ebf341f3e72d", "642d0fe2b87db3ecb92103744020cbb090e69383ec054c0136d06a84b643ce97"]],
  [devSite + "/🧪️tests/route.test.ts", ["c1cdbe352fad1b357088a635cd1e3f9b7db15d77638464ddf48b09a35aed6f3e", "6ea995f8c559a1a420a839de650f4a517e0c91ccbb5e88822670689f046d9c42"]],
] : stage === "lb" ? [
  [devSite + "/🟦️.ts", ["2673f2030795b1052d3085bbe97ffd07317c351ea8ccfecac403b3e36889edb1", "1506dedbd8cadb59e44a6abf7ffa303145bb55469c12ca7f949bbea3648745a8"]],
  [distribution + "/📜️script.ts", ["cac1c75e37492cba43650c6e9b6d508bf477d355af1641cb6dab3b729d7ed6f4", "269686b811a5ace353acb5c156cc920d5d0de3813c7ca33e4510ebf341f3e72d"]],
  [session + "/🌐️static-site/📤️.ts", ["48d459bb2b08d4fe4581824c118f1ede61566803554eab297878a971954cb9e1", "d4dea689f05b37c1eba763aac865ad3c9926b6244c29e925b09814971fe21908"]],
  [session + "/🧪️tests/proof.test.ts", Array(2).fill("f0dd22be3963af3c81c80a6f0ee601a19cfe46504b97c5ea6605b5963f76f752")],
  [session + "/🧪️tests/proof.json", Array(2).fill("20f388a609e10157c19989553787009e09a99478ddfe9fa159bef392314c730b")],
] : [
  [devSite + "/🟦️.ts", ["d55ceaf9616eb7c3afd2ffd6648896a374b68c14363b7113baf9dc2dffdbf9ee", "2673f2030795b1052d3085bbe97ffd07317c351ea8ccfecac403b3e36889edb1"]],
  [devSite + "/📜️script.ts", ["12a7a9419883d4e9333b500aeeca8719c6d3bf4ae0f56b95cb1496aa6d0ec333", "dca00b035205601f20bfd19a9ea9fef50d2f914486bb50cb7aa4a2e6d5844376"]],
  [distribution + "/📜️script.ts", ["19669cb788f58cac3751bfe9d755f5bb235802f7423dc7bf743f78f7f83339c6", "cac1c75e37492cba43650c6e9b6d508bf477d355af1641cb6dab3b729d7ed6f4"]],
]);
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
const physical = async (target: string) => {
  try {
    assert((await lstat(target)).isFile(), target);
    return await readFile(target);
  } catch (failure) {
    if ((failure as NodeJS.ErrnoException).code === "ENOENT") return null;
    throw failure;
  }
};
const candidates = new Map<string, Buffer>(), originalBases = new Map<string, string>();
const replaced = new Set<string>(), deletions = new Set<string>(), sources = new Map<string, string>();
const destination = join(generated, stage);
for (const [id, pin] of stages) {
  const root = join(generated, id), manifest = join(root, "stage.json"), tree = join(root, "tree");
  const metadata = await readFile(manifest);
  assert.equal(hash(metadata), pin, id);
  sources.set(manifest, pin);
  const definition = JSON.parse(metadata.toString()) as { id:string; bases:Record<string,string>; deletes:string[] };
  assert.equal(definition.id, id);
  for (const [path, base] of Object.entries(definition.bases)) {
    assert(!originalBases.has(path) || originalBases.get(path) === base, path);
    originalBases.set(path, base);
  }
  for (const path of definition.deletes) {
    assert(!deletions.has(path), path);
    deletions.add(path);
  }
  for (const row of await readdir(tree, { recursive: true, withFileTypes: true })) {
    if (row.isDirectory()) continue;
    assert(row.isFile(), row.name);
    const input = join(row.parentPath, row.name), path = relative(tree, input).split(sep).join("/");
    const bytes = await readFile(input), previous = candidates.get(path);
    if (previous) {
      assert(!replaced.has(path), path + " was already replaced");
      assert.deepEqual([hash(previous), hash(bytes)], replacements.get(path), path);
      replaced.add(path);
    }
    sources.set(input, hash(bytes));
    candidates.set(path, bytes);
  }
}
assert.equal(replaced.size, replacements.size);
if(stage === "lh"){
 const unused=new Map([
  [proof + "/🧩️law/🟦️.ts","54db97f831c502b1c5d6d871059f8a7acd8e8550e90cddceb3d87d59e7b04877"],
  [proof + "/🧪️tests/🔣️.json","683bed58dd980ab3b2023293e1bfacd479fbe531efbb07500647266ebe7c1d17"],
  [proof + "/🧪️tests/🟦️.test.ts","e3b4f8bec0f919dd5e616685d8d323755fdc4dd4d3563b897f0b4152d550fd41"],
 ]);
 for(const [path,digest] of unused){
  assert.equal(hash(candidates.get(path)!),digest,path);assert.equal(await physical(path),null,path);candidates.delete(path);
 }
 const script=distribution+"/📜️script.ts";
 const base=await readFile(join(generated,"kw","base","fdf2c27d49050f3e1d4bb4035d3779e654b1d598730eec4986e32bc88df0abb8"));
 assert.equal(hash(base),originalBases.get(script));
 const liveScript=await physical(script);assert(liveScript);
 const before='distributionArtifactInputsV1(repositoryCachePartitionRootV1(workspace, "products"), mode, environment, factories);';
 const after=before.replace("factories);","factories, contribution?.omitUndeclaredGraph);");
 assert.equal(base.toString().split(before).length,2);
 assert.equal(liveScript.toString(),base.toString().replace(before,after));
 const staged=candidates.get(script)!.toString();assert.equal(staged.split(before).length,2);
 candidates.set(script,Buffer.from(staged.replace(before,after)));originalBases.set(script,hash(liveScript));
 const borrower=plugin+"/🌐️browser-bundle/🏗️materialization/👓️local-site/🟦️.ts";
 const live=await physical(borrower);assert(live&&live.equals(candidates.get(borrower)!));candidates.delete(borrower);
}

if((stage === "ln" || stage === "lo")){
 const producer=session+"/🌐️static-site/🏗️producer/🟦️.ts";
 const oldTest=session+"/🌐️static-site/🧪️tests/producer.test.ts";
 for(const [path,digest] of [
  [producer,"d772de999ee8648fb438a6d10b5c1304017d621e757060b1c8cc2caa1d23f77c"],
  [oldTest,"4b2771120f9653865e1adc72cd4dd54bb077c1dcbd82dee0fa60d971636dc047"],
 ]){
  assert(deletions.has(path),path);
  const bytes=await physical(path);
  assert(bytes);
  assert.equal(hash(bytes),digest,path);
  originalBases.set(path,digest);
 }
 const path=session+"/🌐️static-site/📤️.ts";
 const candidate=candidates.get(path)!.toString();
 const live=(await physical(producer))!.toString();
 const start="   const compact=", end="   const projection=";
 const section=(source:string)=>source.slice(source.indexOf(start),source.indexOf(end));
 assert(section(candidate).includes("source:owners.map(compact)"));
 assert(section(live).includes("source:source.map(compact)"));
 candidates.set(path,Buffer.from(candidate.replace(section(candidate),section(live))));
 const testPath=session+"/🧪️tests/proof.test.ts";
 const test=candidates.get(testPath)!.toString();
 const before='const row={pluginId:"alpha",cratePath:"crate/a",dependsOn:[],consumes:[]},';
 const after='const row={pluginId:"alpha",cratePath:"crate/a",dependsOn:[],consumes:[],contributes:["topic"]},';
 assert.equal(test.split(before).length,2);
 candidates.set(testPath,Buffer.from(test.replace(before,after)
  .replace('runtimeParseTomlV1:()=>({package:{metadata:{semio:{playground:[{variant:"demo"}]}}}})', 'runtimeParseTomlV1:(manifest:string)=>({package:{metadata:{semio:{playground:manifest.includes("crate/a/")?[{variant:"demo"}]:[]}}}})')
  .replace('readText:()=>"fixture"','readText:(path:string)=>path')
  .replace('generateComponentSourceRegistry:()=>[row]', 'generateComponentSourceRegistry:()=>[row,{...row,pluginId:"outside",cratePath:"crate/outside",contributes:[]}]')
  .replace('()=>[{...row,contributes:[]}]','()=>[row]')
  .replace('expect(value.declared).toEqual(["alpha"]);','expect(value.declared).toEqual(["alpha"]);expect(value.source.map((item:{pluginId:string;contributes:string[]})=>[item.pluginId,item.contributes])).toEqual([["alpha",["topic"]],["outside",[]]]);expect(value.verified.map((item:{pluginId:string})=>item.pluginId)).toEqual(["alpha"]);')));
}
assert.equal(candidates.size, stage === "lr" ? 78 : (stage === "ln" || stage === "lo") ? 72 : stage === "lh" ? 67 : stage === "lf" ? 70 : stage === "kz" ? 66 : 69);
if(stage === "lf"){
 const owner="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🟦️.ts";
 assert.equal(hash(candidates.get(owner)!),"3b6e41e998b238374a41e7cfcbbac8f79a86894188c22623480497ae00362029");
}
assert.equal(deletions.size, 5);
const paths = [...candidates.keys(), ...deletions], bases = new Map<string, string>();
for (const path of paths) {
  assert(!path.startsWith("/") && !path.includes("\\") && path.split("/").every(part => part && part !== "." && part !== ".."));
  const file = await physical(path), candidate = candidates.get(path), expected = originalBases.get(path);
  if (!file) {
    assert.equal(expected, undefined, path);
    continue;
  }
  const live = hash(file);
  assert(live === expected || candidate && live === hash(candidate), path + " differs from the base and candidate");
  bases.set(path, live);
}
const verify = async () => {
  for (const [input, pin] of sources) assert.equal(hash(await readFile(input)), pin, input);
  for (const path of paths) {
    const file = await physical(path);
    assert.equal(file ? hash(file) : undefined, bases.get(path), path);
  }
};
const targets = [...candidates.keys()].map(path => join(destination,"tree",path));
const maximum = Math.max(...targets.map(path => path.length));
assert(maximum <= 256, "Maximum stage file path " + maximum);
await verify();
await mkdir(destination);
try {
  for (const [path, bytes] of candidates) {
    const target = join(destination, "tree", path);
    await mkdir(dirname(target), { recursive: true });
    await writeFile(target, bytes, { flag: "wx" });
    assert.equal(hash(await readFile(target)), hash(bytes), path);
  }
  const definition = { version:1, id:stage, lane:"agent", title:"Verify exact Jack site publication", bases:Object.fromEntries(bases), deletes:[...deletions] };
  await verify();
  const encoded = JSON.stringify(definition, null, 2) + "\n";
  await writeFile(join(destination, "stage.json"), encoded, { flag: "wx" });
  console.log(JSON.stringify({ stage, digest:hash(Buffer.from(encoded)), files:candidates.size, bases:bases.size, deletes:deletions.size, maximum }));
} catch (error) {
  await rm(destination, { recursive: true, force: true });
  throw error;
}
