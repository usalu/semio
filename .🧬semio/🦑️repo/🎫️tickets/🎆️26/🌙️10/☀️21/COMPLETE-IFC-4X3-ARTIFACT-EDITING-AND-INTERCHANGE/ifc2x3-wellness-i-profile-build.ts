import assert from 'node:assert/strict';
import {dirname,resolve,sep} from 'node:path';
import {pathToFileURL} from 'node:url';
import {file,update} from './ifc2x3-wellness-i-profile-overlay.ts';
const output=process.argv[2];assert.ok(output&&resolve(output).startsWith(resolve(import.meta.dirname,'🗑️generated')+sep));const candidate=update(),buildFile=resolve('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/build.ts'),build=Bun.build.bind(Bun);
Bun.build=options=>build({...options,plugins:[...(options.plugins??[]),{name:'wellness-i-profile-build',setup(builder){builder.onLoad({filter:/ifc\/📐️geometry\/🟦️\.ts$/},()=>({contents:candidate,loader:'ts',resolveDir:dirname(file)}))}}]});
try{await import(pathToFileURL(buildFile).href)}finally{Bun.build=build}
