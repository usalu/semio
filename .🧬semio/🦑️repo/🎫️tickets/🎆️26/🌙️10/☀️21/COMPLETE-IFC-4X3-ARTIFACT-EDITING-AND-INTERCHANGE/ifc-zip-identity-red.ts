import {expect,test} from "bun:test";
import {readFile} from "node:fs/promises";
import cases from "./ifc-zip-identity-cases.json";
test("accepted ZIP names survive export filename selection",async()=>{const source=await readFile("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/app.ts","utf8");const text=source.match(/function nativeFilename\(source: string\): string \{[\s\S]*?\n\}/)?.[0];if(!text)throw Error("nativeFilename anchor");const fn=Function(text.replace("source: string","source").replace("): string",")")+";return nativeFilename;")();for(const row of cases.cases.filter(row=>row.expected==="accept"))expect(fn(row.name)).toBe(row.name);});
