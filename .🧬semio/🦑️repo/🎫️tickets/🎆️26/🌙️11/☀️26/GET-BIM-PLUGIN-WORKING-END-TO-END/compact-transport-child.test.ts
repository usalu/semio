import {expect,test} from 'bun:test';
import {mkdtempSync,rmSync,writeFileSync} from 'node:fs';
import {join,resolve} from 'node:path';
import {compactResultOutcomeV1} from './compact-result-contract.ts';

test('real owned child transport captures the nonce-bound stdout result only',async()=>{
 const {runDiskWatermarkReclaimV1}=await import(resolve('🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌡️host-capacity/🧹️disk-watermark/🔌️real/🟦️.ts'));
 const dir=mkdtempSync(join(import.meta.dir,'🗑️generated','compact-child-')),script=join(dir,'child.mjs');
 try{
  writeFileSync(script,`const nonce=process.env.SEMIO_DISK_COMPACT_RESULT_NONCE;const value={version:1,kind:'semio.cache.idle-compaction-result',nonce,entries:[{image:'rust',scope:'image',result:'busy'}]};const line='semio-idle-compaction-result-v1 '+JSON.stringify(value);console.log('progress-ok');if(process.env.TEST_RECEIPT_MODE==='stderr')console.error(line);else{console.log(line);if(process.env.TEST_RECEIPT_MODE==='duplicate')console.log(line);}`);
  for(const mode of ['valid','stderr','duplicate'] as const){
   const progress:string[]=[];let pid=0;
   const result=await runDiskWatermarkReclaimV1({workspace:process.cwd(),environment:process.env,command:[process.execPath,script]},{scope:'compact',level:'hard',arguments:['cache','gc','--idle'],environment:{TEST_RECEIPT_MODE:mode},signal:new AbortController().signal,spawned:child=>{pid=child;},progress:line=>progress.push(line)});
   expect(pid).toBeGreaterThan(0);expect(result.exitCode).toBe(0);expect(progress).toContain('progress-ok');expect(compactResultOutcomeV1({transport:result.compaction,image:'rust',usefulBytes:1})).toBe(mode==='valid'?'futile':'failed');
  }
 }finally{rmSync(dir,{recursive:true,force:true});}
});
