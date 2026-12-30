import assert from 'node:assert/strict';
import {dirname,resolve,sep} from 'node:path';
import {file,update} from './ifc2x3-identity-measure-scan-overlay.ts';
const outdir=process.argv[2];assert.ok(outdir&&resolve(outdir).startsWith(resolve(import.meta.dirname,'🗑️generated')+sep));const contents=update(),result=await Bun.build({entrypoints:[file],outdir,target:'bun',format:'esm',plugins:[{name:'identity-worker',setup(builder){builder.onLoad({filter:/edition-worker\.ts$/},()=>({contents,loader:'ts',resolveDir:dirname(file)}))}}]});if(!result.success)throw Error(result.logs.map(String).join('\n'));
