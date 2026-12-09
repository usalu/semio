import {expect,test} from "bun:test";
import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {referencedDefinitionsV1} from "../../../../../../../../../🔨️modules/🧬️schema/🗜️runtime-subset/🟦️.ts";
import {GENERATION_RUNTIME_FILE_V1,GENERATION_RUNTIME_ROOTS_V1,GENERATION_RUNTIME_SOURCE_V1,generationRuntimeSubsetV1,generationRuntimeTextV1} from "../../🧬️schema/🗜️runtime/🟦️.ts";

const runtime=JSON.parse(readFileSync(GENERATION_RUNTIME_FILE_V1,"utf8"));

test("the checked-in runtime subset is exactly what the generator writes from the full schema",()=>{
 expect(readFileSync(GENERATION_RUNTIME_FILE_V1,"utf8")).toBe(generationRuntimeTextV1());
 expect(runtime).toEqual(generationRuntimeSubsetV1());
});

test("every embedded definition equals the full definition, the subset is closed under references and carries the digest of the full schema",()=>{
 const bytes=readFileSync(GENERATION_RUNTIME_SOURCE_V1),full=JSON.parse(bytes.toString("utf8")).definitions;
 expect(runtime.sha256).toBe(createHash("sha256").update(bytes).digest("hex"));
 for(const name of GENERATION_RUNTIME_ROOTS_V1) expect(runtime.definitions[name]).toEqual(full[name]);
 for(const [name,definition] of Object.entries(runtime.definitions)){
  expect(definition).toEqual(full[name]);
  for(const reference of referencedDefinitionsV1(definition)) expect(Object.keys(runtime.definitions)).toContain(reference);
 }
 for(const language of ["en","de"]) expect(Object.keys(runtime.definitions.Messages.const)).toContain(language);
});

test("the Rust reader reads only definitions the subset carries",()=>{
 const dir=fileURLToPath(new URL("../../📖️documents/",import.meta.url));
 const sources=["🦀️.rs","current_assembly.rs","public_catalogue.rs","verdict.rs"].map(file=>readFileSync(dir+file,"utf8")).join("\n");
 const names=[...sources.matchAll(/\bSCHEMA\["definitions"\]\["(\w+)"\]/g),...sources.matchAll(/validator\("(\w+)"\)/g)].map(match=>match[1]!);
 expect(names.length).toBeGreaterThan(0);
 for(const name of names) expect(GENERATION_RUNTIME_ROOTS_V1 as readonly string[]).toContain(name);
 expect(sources).not.toMatch(/include_str!\("\.\.\/🧬️schema\/🔣️\.json"\)/);
});
