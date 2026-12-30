import { plugin } from "bun";
import { existsSync } from "node:fs";
import { resolve, dirname } from "node:path";
const stage=resolve(import.meta.dir,"🗑️generated/mf/tree"),me=resolve(import.meta.dir,"🗑️generated/me/tree"),live=resolve(import.meta.dir,"../../../../../../..");
plugin({name:"mf-live-fallback",setup(build){build.onResolve({filter:/^\.{1,2}\//},args=>{const target=resolve(dirname(args.importer),args.path),base=[stage,me,live].find(x=>target.startsWith(x+"/"));if(base){const tail=target.slice(base.length);for(const root of [stage,me,live]){const candidate=root+tail;if(existsSync(candidate))return {path:candidate};}}})}});
