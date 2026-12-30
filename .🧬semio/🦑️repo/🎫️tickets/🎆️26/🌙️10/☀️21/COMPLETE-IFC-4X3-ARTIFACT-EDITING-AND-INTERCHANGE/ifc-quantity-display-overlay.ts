import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {dirname,resolve} from 'node:path';
import {plugin} from 'bun';
export const panel=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-panel.ts');
export const adapter=resolve(import.meta.dirname,'ifc-quantity-display-adapter.ts');
export const panelPreimage='b4c756342e34b75772d5319dafb06e07837006d2ebf0d07c1de7ff11a68559d4',adapterPin='c11e5118f843f9d5dec1987a526b61a1d4013b7983d3dbd52564a25f8564af72';
const sha=(s:string)=>createHash('sha256').update(s).digest('hex');
export function panelSource(source:string,helper:string){
 if(sha(source)!==panelPreimage||sha(helper)!==adapterPin)throw Error('quantity display preimage changed');
 const anchor='const rowText = (row: EarlierPropertyRow | undefined) => row?.value.kind === "label" || row?.value.kind === "scalar" || row?.value.kind === "quantity" ? row.value.value : "";';
 if(source.split(anchor).length!==2)throw Error('quantity display anchor');
 const body=helper.replace('export function displayQuantityDecimal','function displayQuantityDecimal');
 return source.replace(anchor,body+'\nconst rowText = (row: EarlierPropertyRow | undefined) => row?.value.kind === "quantity" ? displayQuantityDecimal(row.value.value) ?? row.value.value : row?.value.kind === "label" || row?.value.kind === "scalar" ? row.value.value : "";');
}
export function updates(){return new Map([[panel,panelSource(readFileSync(panel,'utf8'),readFileSync(adapter,'utf8'))]]);}
export function register(){const sources=updates();plugin({name:'quantity-display',setup(build){for(const [path,contents] of sources){const filter=new RegExp('^'+path.replace(/[.*+?^${}()|[\]\\]/g,'\\$&')+'$');build.onLoad({filter},()=>({contents,loader:'ts',resolveDir:dirname(path)}));}}});}
