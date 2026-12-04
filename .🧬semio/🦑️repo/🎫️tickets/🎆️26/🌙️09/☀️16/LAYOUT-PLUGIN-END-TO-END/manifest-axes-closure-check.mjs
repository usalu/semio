import assert from 'node:assert/strict';
import {resolve} from 'node:path';
import {readFileSync} from 'node:fs';
import {build} from 'esbuild';
const root=process.cwd(),base='🧰️framework/🔨️modules/🛂️manifest/',axes='🧰️framework/🔨️modules/🖱️ui/🎚️axes/🔣️.json',generated=base+'🤖️generated/🎚️ui-axes/🟦️.ts';
for(const entry of ['📥️mutation-input-schema/🟦️.ts','🔁️host-effects-choices-and-fault-notices/🟦️.ts','🟦️.ts']){
 const result=await build({entryPoints:[resolve(base,entry)],bundle:true,platform:'node',format:'esm',write:false,metafile:true,packages:'external',logLevel:'silent'});
 const inputs=Object.keys(result.metafile.inputs);assert(inputs.includes(axes),`${entry} omits canonical axes`);assert(!inputs.includes(generated),`${entry} imports generated axes`);
}
const fixture=JSON.parse(readFileSync(axes,'utf8'));const actual=await import(resolve(base,'🏷️localized-labels/🟦️.ts'));assert.deepEqual(actual.SHELL_LOCALES,fixture.locales.map(x=>x.id));assert.deepEqual(actual.SHELL_TERMINOLOGIES,fixture.terminologies.map(x=>x.id));for(const v of actual.SHELL_LOCALES)assert(actual.isShellLocale(v));for(const v of actual.SHELL_TERMINOLOGIES)assert(actual.isShellTerminology(v));assert(!actual.isShellLocale('invalid'));assert(!actual.isShellTerminology('invalid'));console.log('manifest axes closure and runtime passed');
