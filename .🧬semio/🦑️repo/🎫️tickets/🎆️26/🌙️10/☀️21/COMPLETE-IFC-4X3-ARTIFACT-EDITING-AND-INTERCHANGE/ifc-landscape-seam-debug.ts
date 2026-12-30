/** 🔎 Exposes the existing repair refusal path for one read-only diagnostic run. */
import {readFileSync} from 'node:fs';
import {resolve,dirname} from 'node:path';
import {plugin} from 'bun';
const file=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/geometry/triangulated.ts'),text=readFileSync(file,'utf8'),start=text.indexOf('*repairExactSeamsSteps()'),end=text.indexOf('*previewValidationSteps()',start);if(start<0||end<0)throw Error('missing repair');
let section=text.slice(start,end);section=section.replace("if(error instanceof Error&&(error.message.startsWith('boolean-')||error instanceof IfcStepError&&error.code==='geometry.triangulation'))return;","console.log('seam topology',String(error));throw error;");const content=text.slice(0,start)+section+text.slice(end);
const boolean=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/📐️geometry/🧊️boolean/🟦️.ts'),body=readFileSync(boolean,'utf8').replaceAll('fail("self-intersecting-solid")','(console.log("intersection witness",JSON.stringify({a:a.ids,ap:a.p,b:b.ids,bp:b.p})),fail("self-intersecting-solid"))');
plugin({name:'landscape-seam-debug',setup(builder){builder.onLoad({filter:/triangulated\.ts$/},()=>({contents:content,loader:'ts',resolveDir:dirname(file)}));builder.onLoad({filter:/boolean\/🟦️\.ts$/},()=>({contents:body,loader:'ts',resolveDir:dirname(boolean)}))}});
