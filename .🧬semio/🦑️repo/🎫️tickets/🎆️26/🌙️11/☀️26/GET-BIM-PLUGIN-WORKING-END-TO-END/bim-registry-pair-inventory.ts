import { dirname, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import Ajv from "ajv";

const [root] = Bun.argv.slice(2);
const registry = resolve(root,"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry");
const load = (path: string) => import(pathToFileURL(resolve(registry,path)).href);
const { DESCRIPTOR_JSON_REL_PATH, findPluginCargoFiles, parseComponentSourceOwnerV1 } = await load("🔎️discovery/🟦️.ts");
const { verifySemanticDescriptorPairBytesV1 } = await load("✅️catalog-verification/🧬️descriptor-pair/🟦️.ts");
const schema = await Bun.file(resolve(registry,"🛂️descriptor-verification/🧬️schema/🔣️.json")).json();
const validate = new Ajv({ strict:false, allErrors:true }).compile(schema);
const results = [];
for (const manifest of findPluginCargoFiles(root)) {
  const owner = parseComponentSourceOwnerV1(manifest,root);
  const json = resolve(root,owner.cratePath,...DESCRIPTOR_JSON_REL_PATH);
  try {
    const [jsonBytes, packBytes] = await Promise.all([Bun.file(json).bytes(),Bun.file(resolve(dirname(json),"🛂️.descriptor.semio")).bytes()]);
    if (!validate(JSON.parse(new TextDecoder().decode(jsonBytes)))) throw Error(JSON.stringify(validate.errors));
    const pair = verifySemanticDescriptorPairBytesV1(jsonBytes,packBytes);
    if(pair.pluginId !== owner.pluginId || pair.packageId !== owner.packageId || pair.role !== owner.role) throw Error("Pair identifies a different owner");
    results.push({ pluginId:owner.pluginId, valid:true });
  } catch (error) {
    results.push({ pluginId:owner.pluginId, valid:false, error:error instanceof Error ? error.message : String(error) });
  }
}
console.log(JSON.stringify({ checked:results.length, valid:results.filter(row=>row.valid).length, results },null,2));
