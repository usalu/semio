import {join,relative,resolve,isAbsolute} from 'node:path';
import {mkdir,readFile,writeFile} from 'node:fs/promises';
import {admitAcceptanceSite,verifySiteSeal} from './static-site-seal.mjs';
import {servePagesStatic} from './serve-pages-static.ts';
import {validInheritedForm} from './inherited-form-evidence.mjs';
const [siteArg,sealArg,outArg]=process.argv.slice(2);if(!siteArg||!sealArg||!outArg||process.argv.length!==5)throw Error('usage: site seal.json new-output-directory');
const gen=resolve(import.meta.dir,'🗑️generated'),site=resolve(siteArg),output=resolve(outArg),part=relative(gen,output);if(!part||part.startsWith('..')||isAbsolute(part))throw Error('output must be a new directory inside ticket generated');
const seal=JSON.parse(await readFile(sealArg,'utf8')),admission=await admitAcceptanceSite(site,seal);await mkdir(output,{recursive:false});await writeFile(join(output,'seal-before.json'),JSON.stringify(admission.identity,null,2));
const server=await servePagesStatic(site);let code=1;
try{const child=Bun.spawn(['repo','capacity','run','--memory=1400','--','repo','tools','exec','--light','bun','--',join(import.meta.dir,'inherited-form-journey.ts')],{env:{...process.env,PDF_PANE_URL:server.url.href,PDF_JOURNEY_OUT:join(output,'browser'),PDF_JOURNEY_FIXTURES:join(output,'fixtures'),PDF_ACCEPTANCE_PYTHON:join(gen,'oracle-venv/bin/python')},stdout:'inherit',stderr:'inherit'});code=await child.exited;
 if(code===0){const rows=JSON.parse(await readFile(join(output,'browser','journey.json'),'utf8'));if(rows.length!==4)throw Error('expected two locale verdict pairs');for(const [i,locale] of ['en','de'].entries()){const files={fixture:await readFile(join(output,'browser','inherited-form-'+locale+'-input.pdf')),saved:await readFile(join(output,'browser','inherited-form-'+locale+'.pdf')),resaved:await readFile(join(output,'browser','inherited-form-'+locale+'-reopened.pdf'))};if(!validInheritedForm(locale,rows.slice(2*i,2*i+2),files))throw Error('evidence refused: '+locale);}}
}finally{server.stop(true);await admission.assertUnchanged();const after=await verifySiteSeal(site,seal.captureSha256,seal);await writeFile(join(output,'seal-after.json'),JSON.stringify(after,null,2));}process.exitCode=code;
