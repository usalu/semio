import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import {resolve} from "node:path";
import {sourceCutOptionV1,sourceCutResumeArgumentsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/📸️cut-flag/🟦️.ts";

test("explicit source cuts remain scoped and unrelated commands remain unchanged",()=>{const root=resolve(import.meta.dir,"../../../../../../.."),entry=readFileSync(resolve(root,"📜️script.ts"),"utf8"),digest="a".repeat(64);expect(entry).toContain("const args = process.argv.slice(2)");expect(entry).not.toContain("defaultPlaygroundSourceCutArgumentsV1");for(const value of ["--source-cut","--source-cut="+digest,"--source-cut=gis","--source-cut=gis@"+digest])expect(sourceCutOptionV1(value)).toBe(true);expect(sourceCutOptionV1("--other")).toBe(false);expect(sourceCutResumeArgumentsV1(["dev","playground","cad","react","prototype","--source-cut"],digest)?.at(-1)).toBe("--source-cut="+digest);});

test("restart owner loads and preserves edit retry classification",async()=>{const root=resolve(import.meta.dir,"../../../../../../.."),f=resolve(root,"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧷️format-stamps/🔄️reexec/🟨️.mjs"),source=readFileSync(f,"utf8");expect(source).not.toContain("sealedPhaseV1");expect(source).toContain('stale.origin==="edit"');const api=await import(f);expect(typeof api.runWithStaleReexecV1).toBe("function");});
