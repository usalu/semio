import {readFileSync,writeFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {pathToFileURL} from 'node:url';
const base=resolve('✏️s/🔌️plugins/📑️tender');
const load=async p=>import(pathToFileURL(resolve(base,p)).href);
const {writeGaeb}=await load('formats/gaeb.ts');
const {writeOnorm}=await load('formats/onorm.ts');
const {readXml}=await load('formats/xml.ts');
const {writeSia,readSia}=await load('formats/sia.ts');
const json=p=>JSON.parse(readFileSync(resolve(base,p),'utf8'));
const basic=json('formats/tests/tender.json');
const nested=json('formats/tests/nested-tender.json');
nested.date='2026-12-28';
const sia=json('🧪️tests/sia-cases.json');
sia.items.forEach((v,i)=>v.id=`row-${i+1}`);
const out=resolve(base,'🗿️artifacts/🧪️exchange');
for(const [name,source,decode] of [
 ['gaeb-basic.x82',writeGaeb(basic,'82','2026-12-28'),readXml],
 ['gaeb-nested.x82',writeGaeb(nested,'82','2026-12-28'),readXml],
 ['onorm-basic.onlv',writeOnorm(basic,'2026-12-28'),readXml],
 ['onorm-nested.onlv',writeOnorm(nested,'2026-12-28'),readXml],
 ['sia-basic.e1s',writeSia(sia),readSia],
]) {
 writeFileSync(resolve(out,name),source);
 writeFileSync(resolve(out,name.replace(/\.[^.]+$/,'.expected.json')),JSON.stringify(decode(source),null,2)+'\n');
 console.log(name,decode(source).items.length);
}
