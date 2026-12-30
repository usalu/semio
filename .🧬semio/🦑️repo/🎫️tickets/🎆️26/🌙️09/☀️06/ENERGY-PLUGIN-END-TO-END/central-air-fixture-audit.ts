import {readdir,readFile,writeFile,mkdir} from 'node:fs/promises';
import {join,relative} from 'node:path';
import {isDeepStrictEqual} from 'node:util';
import {createHash} from 'node:crypto';
import Ajv from 'ajv';
const root=process.cwd();
const any=join(root,'✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any');
const fixture=join(any,'🧪️tests/🧫️fixtures');
const ticket=join(root,'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END');
const json=async(p:string)=>JSON.parse(await readFile(p,'utf8'));
const schema=await json(join(any,'🧬️schema/📸️snapshot/⚡️model/🔣️.json'));
const prior=structuredClone(schema); prior.required=prior.required.filter((x:string)=>x!=='air_system_designs');
const beforeValidate=new Ajv({strict:false,allErrors:true}).compile(prior);
const afterValidate=new Ajv({strict:false,allErrors:true}).compile(schema);
async function* walk(dir:string):AsyncGenerator<string>{for(const e of await readdir(dir,{withFileTypes:true})){const p=join(dir,e.name);if(e.isDirectory())yield* walk(p);else if(e.isFile()&&e.name.endsWith('.json'))yield p;}}
const corpus=join(fixture,'📸️snapshot/🧳️state/🔣️.json');
const files=[corpus];for await(const p of walk(join(fixture,'🧬️mutations')))if(p.includes('/📸️snapshot/')&&p.endsWith('/🔣️.json'))files.push(p);
let missing=0,present=0,passed=0,invalid=0;const failures:any[]=[];const rows:any[]=[];
for(const p of files){const text=await readFile(p,'utf8');const doc=JSON.parse(text);const m=doc.model;
 if(!m||typeof m!=='object'||Array.isArray(m)){failures.push({path:relative(root,p),issue:'no model object'});continue;}
 const complete=['zones','surfaces','air_loops','plant_loops','materials','constructions'].every(k=>Array.isArray(m[k]));
 if(!complete){failures.push({path:relative(root,p),issue:'model is partial'});continue;}
 if(Object.hasOwn(m,'air_system_designs')){present++;continue;}
 missing++;const matches=[...text.matchAll(/"plant_loops"\s*:/g)];
 if(matches.length!==1){failures.push({path:relative(root,p),issue:'ambiguous plant_loops anchor',count:matches.length});continue;}
 const index=matches[0].index!;const prefix=text.slice(text.lastIndexOf('\n',index)+1,index);const separator=/^[ \t]*$/.test(prefix)?'\n'+prefix:'';const candidate=text.slice(0,index)+'"air_system_designs": [],'+separator+text.slice(index);
 const amended=JSON.parse(candidate);delete amended.model.air_system_designs;
 if(!isDeepStrictEqual(doc,amended)){failures.push({path:relative(root,p),issue:'non-air semantic change'});continue;}
 const validBefore=beforeValidate(m);const errorsBefore=JSON.stringify(beforeValidate.errors??[]);const changed=JSON.parse(candidate).model;const validAfter=afterValidate(changed);const errorsAfter=JSON.stringify(afterValidate.errors??[]);
 if(validBefore!==validAfter||errorsBefore!==errorsAfter){failures.push({path:relative(root,p),issue:'Ajv validation changed',errorsBefore,errorsAfter});continue;}
 if(validAfter)passed++;else invalid++;
 rows.push({path:relative(root,p),sha256:createHash('sha256').update(text).digest('hex'),anchor:'plant_loops',valid:validAfter,errors:validAfter?[]:afterValidate.errors});
}
await mkdir(join(ticket,'🗑️generated'),{recursive:true});await writeFile(join(ticket,'🗑️generated/central-air-fixture-manifest.json'),JSON.stringify({rows,failures},null,2)+'\n');
console.log(JSON.stringify({scanned:files.length,missing,present,proposed:rows.length,ajvValid:passed,ajvPreexistingInvalid:invalid,failures:failures.length,samples:failures.slice(0,3)},null,2));if(failures.length)process.exitCode=1;
