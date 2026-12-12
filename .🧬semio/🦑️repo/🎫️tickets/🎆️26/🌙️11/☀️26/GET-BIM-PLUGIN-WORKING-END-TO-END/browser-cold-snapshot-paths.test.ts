import {test,expect} from "bun:test";
import {resolve} from "node:path";
import rows from "./browser-cold-snapshot-paths.json" with {type:"json"};
test("cold receiver production paths belong to normal source closure",async()=>{const {snapshotInClosureV1}=await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/⏩️advance/🟦️.ts"));for(const path of rows)expect(snapshotInClosureV1(path,[]),path).toBe(true)});
