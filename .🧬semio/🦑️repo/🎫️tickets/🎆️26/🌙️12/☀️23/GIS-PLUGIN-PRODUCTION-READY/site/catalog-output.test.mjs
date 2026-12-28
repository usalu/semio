import {test,expect} from 'bun:test';
import {mkdtemp,mkdir,symlink,rm} from 'node:fs/promises';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {catalogOutputV1} from './catalog-output.mjs';

test('admits only a single confined scoped catalog destination',async()=>{
 const base=fileURLToPath(new URL('../🗑️generated/',import.meta.url)),root=await mkdtemp(join(base,'catalog-test-'));
 try{await mkdir(join(root,'outside'));await mkdir(join(root,'generated'));const generated=join(root,'generated');
 expect(await catalogOutputV1([],generated)).toBeUndefined();
 expect(await catalogOutputV1(['--check','--output='+join(generated,'catalog')],generated)).toBe(join(generated,'catalog'));
 await expect(catalogOutputV1(['--output='+generated],generated)).rejects.toThrow();
 await expect(catalogOutputV1(['--output='+join(root,'outside')],generated)).rejects.toThrow();
 await expect(catalogOutputV1(['--output=a','--output=b'],generated)).rejects.toThrow();
 await expect(catalogOutputV1(['--output'],generated)).rejects.toThrow();
 await symlink(join(root,'outside'),join(generated,'link'),process.platform==='win32'?'junction':'dir');
 await expect(catalogOutputV1(['--output='+join(generated,'link','catalog')],generated)).rejects.toThrow();
 await mkdir(join(generated,'catalog'));await symlink(join(root,'outside'),join(generated,'catalog','nested'),process.platform==='win32'?'junction':'dir');
 await expect(catalogOutputV1(['--output='+join(generated,'catalog')],generated)).rejects.toThrow();
 }finally{await rm(root,{recursive:true,force:true});}
});
