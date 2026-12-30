import {expect, test} from "bun:test";
import Ajv from "ajv";
import cases from "./wfc-locale-control.json" with {type:"json"};
import schema from "./wfc-locale-control.schema.json" with {type:"json"};
import browserCases from "./wfc-browser-cases.json" with {type:"json"};
import {fillLabelForV1, terminalStateV1, anyTerminalPatternV1} from "./wfc-locale-control.ts";

test("authored Fill and terminal status obey selected locale",()=>{
 expect(new Ajv().validate(schema,cases)).toBe(true);
 for(const row of browserCases.variants) for(const c of cases.labels) expect(fillLabelForV1(process.cwd(),row.examples.directory,c.locale as "en"|"de")===c.text).toBe(c.valid);
 for(const c of cases.statuses) { expect(anyTerminalPatternV1().test(c.text)).toBe(true); expect(terminalStateV1(c.text,c.locale as "en"|"de")).toBe(c.state); }
});
