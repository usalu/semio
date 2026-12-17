import {registerHooks,stripTypeScriptTypes} from 'node:module';
import {readFileSync} from 'node:fs';
registerHooks({load(url,ctx,next){if(url.includes('playground-request/')&&decodeURI(url).endsWith('/🟦️.ts')){let s=readFileSync(new URL(url),'utf8');s=s.replace(/\/\*\* 🚸️ Derives only the parent-verified retained CAD child selection\. \*\/\s*export function rootDevPlaygroundPreparedChildV1\([^\n]+\n/u,'');return {format:'module',source:stripTypeScriptTypes(s,{mode:'transform'}),shortCircuit:true};}return next(url,ctx);}});
const base='../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/';
await import(base+'🎛️commands/🛠️dev/📸️cut/🟦️.ts');console.log('loaded');
