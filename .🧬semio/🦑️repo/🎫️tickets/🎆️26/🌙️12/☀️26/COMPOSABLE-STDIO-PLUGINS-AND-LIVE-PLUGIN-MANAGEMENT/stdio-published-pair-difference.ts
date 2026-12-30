import { readFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual } from "node:util";
import { decodePackValue, packValueToExactJson } from "../../../../../../../🧰️framework/🔨️modules/🎁️packs/🟦️.ts";
import { normalizeCatalogDescriptorEnums } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/✅️catalog-verification/🛡️guards/🟦️.ts";
const root=fileURLToPath(new URL("../../../../../../../🌎️hub/🧩️compositions/🗄️stdio/",import.meta.url));
const roster=JSON.parse(await readFile(join(root,"🧩️composition/🔣️.json"),"utf8")) as {owners:{id:string;main:boolean;root:string}[]};

function compare(left: unknown,right: unknown,path: string,differences: string[]): void {
  if (isDeepStrictEqual(left,right) || differences.length>=10) return;
  if (Array.isArray(left) && Array.isArray(right)) {
    if (left.length!==right.length) differences.push(`${path}.length: ${left.length}/${right.length}`);
    for (let index=0;index<Math.min(left.length,right.length);index++) compare(left[index],right[index],`${path}[${index}]`,differences);
    return;
  }
  if (left && right && typeof left==="object" && typeof right==="object" && !Array.isArray(left) && !Array.isArray(right)) {
    const json=left as Record<string,unknown>, pack=right as Record<string,unknown>;
    for (const key of new Set([...Object.keys(json),...Object.keys(pack)])) compare(json[key],pack[key],`${path}.${key}`,differences);
    return;
  }
  differences.push(path);
}

for(const owner of roster.owners) {
  const component=join(root,owner.main?"🧩️component":join(dirname(owner.root),"🧩️component"));
  try {
    const [jsonBytes,packBytes]=await Promise.all([readFile(join(component,"🔣️.json"),"utf8"),readFile(join(component,"🛂️.descriptor.semio"))]);
    const json=JSON.parse(jsonBytes);
    const pack=packValueToExactJson(decodePackValue(packBytes)) as typeof json;
    const differences:string[]=[];
    compare(normalizeCatalogDescriptorEnums(json),normalizeCatalogDescriptorEnums(pack),"descriptor",differences);
    console.log(JSON.stringify({pluginId:owner.id,jsonProtocol:json.executionProtocol?.appChannelVersion,packProtocol:pack.executionProtocol?.appChannelVersion,jsonTags:json.manifest?.tags??null,packTags:pack.manifest?.tags??null,differences}));
  } catch(error) {
    console.log(JSON.stringify({pluginId:owner.id,error:(error as NodeJS.ErrnoException).code ?? (error as Error).message}));
  }
}
