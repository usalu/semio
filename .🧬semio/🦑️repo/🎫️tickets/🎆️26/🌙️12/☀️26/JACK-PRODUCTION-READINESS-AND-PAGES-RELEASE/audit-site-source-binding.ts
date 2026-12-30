import {readdir,readFile} from "node:fs/promises";
import {join} from "node:path";
const root=join(import.meta.dirname,"🗑️generated/kx/tree");
async function scan(dir:string){for(const e of await readdir(dir,{withFileTypes:true})){const p=join(dir,e.name);if(e.isDirectory())await scan(p);else if(/\.(ts|mjs)$/u.test(e.name)){const lines=(await readFile(p,"utf8")).split("\n");for(let i=0;i<lines.length;i++)if(/publishBuiltLocalSiteV1|withLocalSiteBrowserGroupV1|new LocalSiteSessionScript|withViteArtifactV1|SEMIO_LOCAL_SITE_SOURCE_SNAPSHOT|browserSiteBuildCompletedV1/i.test(lines[i]))console.log(`${p.slice(root.length+1)}:${i+1}:${lines[i].trim()}`)}}}await scan(root);
