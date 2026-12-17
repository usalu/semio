import {expect,test} from "bun:test";
import {parseDrawingSourceTextMetadata} from '../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🖊️drawing/🧬️schema/📸️snapshot/🟦️.ts';
import cases from "./metadata.json";

test("metadata fixture matches the actual drawing owner",()=>{for(const row of cases.strings){for(const key of ["family","size"]){if(row.valid)expect(parseDrawingSourceTextMetadata({[key]:row.value})[key]).toBe(row.value);else expect(()=>parseDrawingSourceTextMetadata({[key]:row.value})).toThrow();}}for(const row of cases.sizes){if(row.valid)expect(parseDrawingSourceTextMetadata({size:row.value}).size).toBe(row.value);else expect(()=>parseDrawingSourceTextMetadata({size:row.value})).toThrow();}});
