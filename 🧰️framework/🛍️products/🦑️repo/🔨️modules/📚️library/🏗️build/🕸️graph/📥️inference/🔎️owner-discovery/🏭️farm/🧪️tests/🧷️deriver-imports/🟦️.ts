/** 🧷️ Contract: every relative module the farm deriver imports (statically or by `import()`) exists, so a child opened for owner discovery never dies with "Cannot find module". The workspace analysis store import named a directory one level too high and killed every deriver child, which the owner then reported as an unavailable project. Oracle: the file system, resolved from the deriver's own directory. */
import{expect,test}from"bun:test";
import{existsSync,readFileSync}from"node:fs";
import{dirname,resolve}from"node:path";

const file=resolve(import.meta.dir,"../../👷️deriver/🟨️.mjs");

test("the relative imports of the deriver resolve to files",()=>{
 const source=readFileSync(file,"utf8"),specifiers=[...source.matchAll(/(?:from\s*|import\s*\(\s*)["'](\.{1,2}\/[^"']+)["']/gu)].map(match=>match[1]!);
 expect(specifiers.length).toBeGreaterThan(3);
 expect(specifiers.filter(specifier=>!existsSync(resolve(dirname(file),specifier)))).toEqual([]);
});
