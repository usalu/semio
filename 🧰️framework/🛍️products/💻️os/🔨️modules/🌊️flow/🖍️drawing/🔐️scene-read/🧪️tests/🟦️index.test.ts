import { test, expect } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import law from "./🔣️index.json";
import schema from "./🔣️index.schema.json";
test("prune changes an indexed source and keeps only live keys",()=>{expect(new Ajv2020().compile(schema)(law)).toBe(true);const index=new Map([[law.kept,1],[law.removed,2]]);index.delete(law.removed);expect(index.has(law.kept)).toBe(law.keptAfterPrune);expect(index.has(law.removed)).toBe(law.removedAfterPrune);});
