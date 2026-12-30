import { expect,test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { plugin } from "bun";
import Decimal from "decimal.js";
import vectors from "./ifc-earlier-local-decimal-cases.json";
import {localDecimalScalar} from "./ifc-earlier-local-decimal-overlay.ts";

const file=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/earlier-property-scalar-ui.ts");
const original=readFileSync(file,"utf8");
plugin({name:"localized-decimal-validation",setup(builder){
  builder.onLoad({filter:/earlier-property-scalar-ui[.]ts$/u},({path})=>path===file?{contents:localDecimalScalar(original),loader:"ts"}:undefined);
}});
const {parseScalarDraft}=await import(pathToFileURL(file).href);
test("German decimal input normalizes once to exact STEP values and preserves parser boundaries",()=>{
  for(const [type,locale,input,expected] of vectors){
    const value=parseScalarDraft(type,input,locale);
    expect(value?.value??null).toBe(expected);
    if(expected!==null&&type!=="IFCTEXT"){
      const decimal=new Decimal(input.replace(",","."));
      expect(decimal.eq(new Decimal(value.value))).toBe(true);
      if(decimal.isZero())expect(decimal.isNegative()).toBe(new Decimal(value.value).isNegative());
    }
  }
});
