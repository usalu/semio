import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { resolve } from 'node:path';
import { renderCatalogFiles } from '../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📽️projection/🟦️.ts';
import { specificCatalogPublicationV1 } from '../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/📣️publication/🟦️.ts';
const root=process.cwd(), publication=specificCatalogPublicationV1(path=>readFileSync(resolve(root,path),'utf8'));
const catalog=renderCatalogFiles(root,undefined,'exclude',publication), row=catalog.playgrounds.find(r=>r.variant==='stdio-idf');
if (!row || row.pluginId!=='energy' || row.app!=='s.energy.model@1/*#editor') throw Error('IDF was not projected');
const destination=process.argv[2]; mkdirSync(destination,{recursive:true}); writeFileSync(destination+'/idf-playground.json',JSON.stringify(row,null,2)+'\n');
console.log(JSON.stringify({row,diagnostics:catalog.diagnostics.length}));
