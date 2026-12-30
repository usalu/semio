import {readFileSync} from 'node:fs';
import {validInheritedForm} from './inherited-form-evidence.mjs';
const [locale,journey,fixture,saved,resaved]=process.argv.slice(2);if(process.argv.length!==7)throw Error('usage: locale journey.json fixture.pdf saved.pdf resaved.pdf');
const all=JSON.parse(readFileSync(journey,'utf8'));const rows=all.length===4?(locale==='en'?all.slice(0,2):all.slice(2,4)):all;
if(!validInheritedForm(locale,rows,{fixture:readFileSync(fixture),saved:readFileSync(saved),resaved:readFileSync(resaved)})||all.some(r=>r.pass!==true))throw Error('invalid inherited form evidence');
console.log(locale+' inherited form evidence and three PDF digests verified');
