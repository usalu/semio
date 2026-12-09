import {chmodSync,lstatSync,readdirSync} from "node:fs";
import {join} from "node:path";

const WRITE=0o222;

function linkDirectoriesV1(generation:string):readonly string[]{
 const modules=join(generation,"node_modules"),found=[generation];
 if(!lstatSync(modules,{throwIfNoEntry:false})?.isDirectory())return found;
 found.push(modules);
 for(const entry of readdirSync(modules,{withFileTypes:true}))if(entry.isDirectory()&&entry.name.startsWith("@"))found.push(join(modules,entry.name));
 return found;
}

/** 🔒️ Seals a published dependency generation: its folder, its `node_modules` and every `@scope` folder lose every write bit, so a later bind, relink or rename into the generation fails with EACCES at the writer instead of silently repointing the links every checkout shares. A Windows folder has no write bit that stops creating entries (the read-only attribute is ignored for folders), so there the seal is a no-op and the ready receipt and the Python oracle of the link set are the only guards.
 * @see https://nodejs.org/api/fs.html#fschmodsyncpath-mode */
export function sealJavascriptDependencyGenerationV1(generation:string):void{
 if(process.platform==="win32")return;
 for(const directory of linkDirectoriesV1(generation).toReversed())chmodSync(directory,lstatSync(directory).mode&0o7777&~WRITE);
}

/** 🔓️ Makes a sealed dependency generation writable again; only the code paths that own the generation (its retirement and its re-publication) call it. */
export function unsealJavascriptDependencyGenerationV1(generation:string):void{
 if(process.platform==="win32")return;
 for(const directory of linkDirectoriesV1(generation))chmodSync(directory,(lstatSync(directory).mode&0o7777)|0o200);
}
