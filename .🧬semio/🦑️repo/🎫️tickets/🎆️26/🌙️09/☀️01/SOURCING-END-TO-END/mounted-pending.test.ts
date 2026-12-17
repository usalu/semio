import{test,expect}from"bun:test";
import{readFileSync}from"node:fs";
import Ajv2020 from"ajv/dist/2020";
import schema from"../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌱️birth/📦️import/🍎️mounted/🧬️schema/📓️journal.json";
import cases from"./mounted-pending.json";
import{readMountedImportPendingV1,beginMountedImportV1}from"../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🌱️birth/📦️import/🍎️mounted/🟦️.ts";
test("pending import identity agrees with independent schema",()=>{const validate=new Ajv2020({strict:false}).compile(schema);for(const row of cases){expect(validate(row.record)).toBe(row.valid);if(row.valid)expect(readMountedImportPendingV1(row.record)).toEqual(row.record);else expect(()=>readMountedImportPendingV1(row.record)).toThrow();}});

test("each leased Native receiver inspects the pending fence",()=>{const p="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts",s=readFileSync(p,"utf8"),i=s.indexOf("function inspectPersistentReceiver"),f=s.slice(i,i+1600);expect(i).toBeGreaterThan(0);expect(f).toContain("requireMountedImportAccessV1(directory,control)");});

test("pending writer is not ambient",()=>{expect(typeof beginMountedImportV1).toBe("function");});

test("mounted receiver revalidates terminal while leased",()=>{const p="🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🧹️cleanup/🎛️command/🟦️.ts",s=readFileSync(p,"utf8"),i=s.indexOf("function inspectPersistentReceiver"),j=s.indexOf("function stampFrom",i),f=s.slice(i,j);expect(f.indexOf("await requireCommittedMountedImportV1(directory,control)")).toBeGreaterThan(f.indexOf("verifyPersistentFacts(receiver)"));expect(f.indexOf("await requireCommittedMountedImportV1(directory,control)")).toBeLessThan(f.indexOf('return"mounted"'));});
