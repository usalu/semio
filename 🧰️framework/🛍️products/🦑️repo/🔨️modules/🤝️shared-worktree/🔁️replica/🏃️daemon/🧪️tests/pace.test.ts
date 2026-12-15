import {test,expect} from "bun:test";
import {readdirSync,readFileSync} from "node:fs";
import {join} from "node:path";
import {fileURLToPath} from "node:url";
import schema from "../🧬️schema/🔣️.json";
import {RESUBSCRIBE_MILLISECONDS_V1} from "../../🟦️.ts";

const root=fileURLToPath(new URL("../../",import.meta.url));
const sources=(directory:string):string[]=>readdirSync(directory,{withFileTypes:true}).flatMap(entry=>entry.isDirectory()?sources(join(directory,entry.name)):entry.name.endsWith(".rs")?[join(directory,entry.name)]:[]);

test("every pace key the Rust daemon reads exists in the schema as a whole number, and the TypeScript twin reads the same value",()=>{
 const pace=schema.definitions.Pace.const as Record<string,unknown>,read=new Set(sources(root).flatMap(file=>[...readFileSync(file,"utf8").matchAll(/\bpace\("(\w+)"\)/gu)].map(match=>match[1]!)));
 expect(read.size).toBeGreaterThan(40);
 expect([...read].filter(key=>!Number.isInteger(pace[key])||(pace[key] as number)<0)).toEqual([]);
 expect(RESUBSCRIBE_MILLISECONDS_V1).toBe(schema.definitions.Pace.const.resubscribeMilliseconds);
});
