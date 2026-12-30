import {test,expect} from "bun:test";
import Ajv from "ajv";
import schema from "../../../../../../../🧰️framework/🔨️modules/🛂️manifest/🪟️view-context/🧬️schema/🔣️.json";
import {parseResolvedPluginViewState} from "../../../../../../../🧰️framework/🔨️modules/🛂️manifest/👁️view-state-and-public-invocation/🟦️.ts";
import vectors from "./bim-recent-window-context.vectors.json";

test("bounded recent window history matches the shared schema",()=>{
 const validate=new Ajv({strict:false}).compile(schema);
 for(const row of vectors){
  const value={locale:"en",terminology:"native",...(row.history===null?{}:{recentWindowIds:row.history})};
  expect(validate(value),row.name).toBe(row.valid);
  if(row.valid)expect(parseResolvedPluginViewState(value).recentWindowIds,row.name).toEqual(row.history??undefined);
  else expect(()=>parseResolvedPluginViewState(value),row.name).toThrow();
 }
});
