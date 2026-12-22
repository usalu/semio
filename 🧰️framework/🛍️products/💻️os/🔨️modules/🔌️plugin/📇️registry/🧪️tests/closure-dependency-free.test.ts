import {test,expect} from "bun:test";
import {existsSync,readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {validateTaxonomyTree} from "./../🗿️taxonomy-validation/🟦️.ts";

const transpiler=new Bun.Transpiler({loader:"ts"});

/** 🧱️ Walks the static relative-import closure of one source file and lists every file naming a third-party validator import. Dynamic imports load on demand and stay outside.
 * @see https://bun.sh/docs/api/transpiler#scanimports */
function thirdPartyImporters(entry:string):Readonly<{files:number;hits:string[]}>{
 const seen=new Set<string>(),hits:string[]=[],todo=[entry];
 while(todo.length){const file=todo.pop()!;if(seen.has(file)||!existsSync(file))continue;seen.add(file);
  const paths=transpiler.scanImports(readFileSync(file,"utf8")).filter(row=>row.kind==="import-statement").map(row=>row.path);
  if(paths.some(path=>path==="ajv"||path.startsWith("ajv/")))hits.push(file);
  for(const path of paths)if(/^\.{1,2}\/.*\.ts$/u.test(path))todo.push(resolve(dirname(file),path));}
 return{files:seen.size,hits};
}

test("taxonomy validation closure stays free of the dev-only schema validator so the command closure captures without dependency-store files",()=>{
 expect(typeof validateTaxonomyTree).toBe("function");
 const closure=thirdPartyImporters(resolve(import.meta.dirname,"..","🗿️taxonomy-validation","🟦️.ts"));
 expect(closure.files).toBeGreaterThan(500);
 expect(closure.hits).toEqual([]);
 expect(thirdPartyImporters(import.meta.path).files).toBeGreaterThan(closure.files);
});
