import {test,expect} from "bun:test";
import {existsSync,readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {validateTaxonomyTree} from "./../🗿️taxonomy-validation/🟦️.ts";

/** 🧱️ Walks the static relative-import closure of one source file and lists every file naming a bare third-party validator import. */
function thirdPartyImporters(entry:string):string[]{
 const seen=new Set<string>(),hits:string[]=[],todo=[entry];
 while(todo.length){const file=todo.pop()!;if(seen.has(file)||!existsSync(file))continue;seen.add(file);const text=readFileSync(file,"utf8");
  if(/(?:from|import\()\s*["']ajv(?:\/[^"']*)?["']/u.test(text))hits.push(file);
  for(const row of text.matchAll(/(?:from|import\()\s*["'](\.{1,2}\/[^"']+\.ts)["']/gu))todo.push(resolve(dirname(file),row[1]!));}
 return hits;
}

test("taxonomy validation closure stays free of the dev-only schema validator so the command closure captures without dependency-store files",()=>{
 expect(typeof validateTaxonomyTree).toBe("function");
 expect(thirdPartyImporters(resolve(import.meta.dirname,"..","🗿️taxonomy-validation","🟦️.ts"))).toEqual([]);
});
