import config from "../../../../../../../🎓️teaching/🏛️architecture/🧍️staffage/🎯️targets/⚛️react/🧪️tests/🎚️config/🟦️.ts";
import { readFileSync, readdirSync } from "node:fs";
import { join, resolve, basename, dirname } from "node:path";
import { inflateSync } from "node:zlib";
const root=resolve("🎓️teaching/🏛️architecture/🧍️staffage/🌐️site/📦️packages/🟦️typescript/dist/release/assets");
const modules=new Map<string,string>();
for(const name of readdirSync(root)){
  if(!name.startsWith("🔣")||!name.endsWith(".js"))continue;
  const path=join(root,name);
  const text=readFileSync(path,"utf8");
  const body=text.slice(text.indexOf(" = ")+3,text.lastIndexOf(";\n\nexport"));
  if(!body.startsWith('{"drawings":'))continue;
  const header=JSON.parse(inflateSync(Buffer.from(JSON.parse(body).header,"base64")).toString());
  modules.set(header.id,path);
}
if(modules.size!==390)throw new Error(String(modules.size));
const release={
  name:"load-verified-release",
  enforce:"pre",
  load(id:string){
    if(!id.startsWith("\0staffage-asset:"))return;
    const path=modules.get(basename(dirname(id)));
    if(!path)throw new Error(id);
    return `import { readFileSync } from "node:fs";const text=readFileSync(${JSON.stringify(path)},"utf8");export default JSON.parse(text.slice(text.indexOf(" = ")+3,text.lastIndexOf(";\\n\\nexport")));`;
  }
};
export default {...config,plugins:[release,...config.plugins]};
