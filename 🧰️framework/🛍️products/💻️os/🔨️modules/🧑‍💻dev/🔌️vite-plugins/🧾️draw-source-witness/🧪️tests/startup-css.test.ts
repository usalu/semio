import {expect,test} from "bun:test";
import postcss from "postcss";
import Ajv2020 from "ajv/dist/2020";
import fixture from "./startup-css.json";
import schema from "./startup-css.schema.json";
import {hasDrawStartupCssImport} from "../🚀️startup/🎨️css/🟦️.ts";

test("recognizes real CSS imports without treating values as rules",()=>{
 expect(new Ajv2020().compile(schema)(fixture)).toBe(true);
 for(const row of fixture){const names:string[]=[];postcss.parse(row.css).walkAtRules(rule=>{names.push(rule.name)});expect(names).toEqual(row.atRules);expect(hasDrawStartupCssImport(row.css)).toBe(row.hasImport);}
});

test("refuses an escaped import that PostCSS cannot parse",()=>{
 const css=String.raw`@\69mport "missing.css";`;
 expect(()=>postcss.parse(css)).toThrow();
 expect(()=>hasDrawStartupCssImport(css)).toThrow();
});
