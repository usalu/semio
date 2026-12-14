import { createRequire } from 'node:module';
import { readFile, writeFile } from 'node:fs/promises';
import { join } from 'node:path';
const require = createRequire(import.meta.url);
const ssf = require('./🗑️generated/xlsx-display-oracle/node_modules/ssf');
const root = process.cwd();
const dest = join(root, '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/🔢️number-format');
const numeric = [[1,'0',[0,12.4,-12.4]],[2,'0.00',[0,12.345,-12.345]],[3,'#,##0',[1234,-1234,1000000]],[4,'#,##0.00',[1234.56,-1234.56]],[9,'0%',[0,0.125,-0.125]],[10,'0.00%',[0.125,-0.125,1.2345]]];
const german = text => text.replaceAll(',', '\u0000').replaceAll('.', ',').replaceAll('\u0000', '.');
const cases = numeric.flatMap(([id,code,values])=>values.map(value=>{const en=ssf.format(code,value);return {id,value,en,de:german(en)};}));
const times = [[20,'h:mm',[0,0.5,0.999]],[21,'h:mm:ss',[0,0.5,0.7503472222222223]],[45,'mm:ss',[0,0.0208333333333333,0.999]],[46,'[h]:mm:ss',[0,1.5,2.25]]].flatMap(([format,code,values])=>values.map(value=>({format,value,display:ssf.format(code,value)})));
const dates = [1900,1904].flatMap(system=>[[14,'mm-dd-yy',[1,59,60,61,45292.5]],[22,'m/d/yy h:mm',[1,61,45292.5]]].flatMap(([format,code,values])=>values.map(value=>({system,format,value,display:ssf.format(code,value,{date1904:system===1904})}))));
for(const [name,value] of [['📊️display.json',{cases}],['🕰️time-display.json',{cells:times}],['📅️date-display.json',{cells:dates}]]){const expected=JSON.stringify(value,null,2)+'\n';if(process.argv.includes('--check')){if(await readFile(join(dest,name),'utf8')!==expected)throw Error('fixture differs: '+name);}else await writeFile(join(dest,name),expected,{flag:'wx'});}
console.log(JSON.stringify({version:require('./🗑️generated/xlsx-display-oracle/node_modules/ssf/package.json').version,numeric:cases.length,times:times.length,dates:dates.length}));
