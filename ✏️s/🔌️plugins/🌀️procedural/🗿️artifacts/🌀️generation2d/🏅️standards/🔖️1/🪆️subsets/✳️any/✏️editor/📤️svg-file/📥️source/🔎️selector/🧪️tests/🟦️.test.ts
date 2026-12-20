import { test, expect } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import rows from "./🔣️.json";
import schema from "./🔣️.schema.json";
test("ordered output selection excludes intermediate drawings",()=>{expect(new Ajv2020().compile(schema)(rows)).toBe(true);for(const row of rows){const picked=new Set<string>();let invalid=false;row.targets.forEach((target,i)=>{if(target!=="output-preview"&&target!=="output-export")return;const value=row.values[i];if(value==="malformed-projection"||value==="nontext-projection"){picked.add("malformed");return;}if(!/^[a-f0-9]{64}$/.test(value)){invalid=true;return;}picked.add(value);});const actual=picked.has("malformed")?"malformed":invalid||picked.size>1?"unsupported":([...picked][0]??null);expect(actual).toBe(row.expect);}});
