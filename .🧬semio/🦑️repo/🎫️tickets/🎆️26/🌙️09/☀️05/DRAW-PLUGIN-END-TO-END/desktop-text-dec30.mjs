import assert from 'node:assert/strict';
import {spawn} from 'node:child_process';
import {existsSync} from 'node:fs';
import {dirname,isAbsolute,relative,resolve,sep} from 'node:path';
import {fileURLToPath,pathToFileURL} from 'node:url';

/** 🔒️ Builds the one release-pinned, fresh-start text journey command. */
export function desktopTextArgsV1({origin,locale,version,output}){
 const url=new URL(origin);assert(['http:','https:'].includes(url.protocol)&&!url.username&&!url.password,'HTTP origin required');
 assert(['en','de'].includes(locale)&&/^[a-f0-9]{64}$/u.test(version??'')&&output,'Locale, SHA-256 release and output required');
 return ['tools','exec','--light','node','--','✏️s/🔌️plugins/🖍️draw/🧪️tests/🌐️browser/🧭️journeys.mjs','--serve',url.href,'--locale',locale,'--output',output,'--journey','textInPlace','--release-version',version,'--blank-start'];
}

if(process.argv[1]&&pathToFileURL(resolve(process.argv[1])).href===import.meta.url){
 const args=process.argv.slice(2),flag=name=>{const i=args.indexOf(name);assert(i>=0&&args[i+1]&&!args[i+1].startsWith('--'),name+' required');return args[i+1];};
 const origin=flag('--serve'),locale=flag('--locale'),version=flag('--release-version'),output=resolve(flag('--output'));
 const generated=resolve(dirname(fileURLToPath(import.meta.url)),'🗑️generated'),local=relative(generated,output);
 assert(local&&!isAbsolute(local)&&local!=='..'&&!local.startsWith('..'+sep)&&!existsSync(output),'Output must be fresh within the ticket generated folder');
 const child=spawn('repo',desktopTextArgsV1({origin,locale,version,output}),{stdio:'inherit'});
 for(const signal of ['SIGINT','SIGTERM'])process.on(signal,()=>child.kill(signal));
 child.on('error',error=>{console.error(error);process.exitCode=1;});child.on('exit',(code,signal)=>{process.exitCode=code??(signal?1:0);});
}
