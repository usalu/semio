import { test, expect } from "bun:test";
import Ajv from "ajv";
import fixture from "./native-origin-routing.json" with {type:"json"};
import { parseNativeOriginArgsV1, resolveNativeOriginRequestV1 } from "./native-origin-routing.mjs";

const valid = new Ajv().compile({type:"object",required:["directory","file","componentScope"],properties:{directory:{enum:["stage","pages"]},file:{type:"string",minLength:1,pattern:"^(?!/)(?!.*(?:^|/)\\.\\.(?:/|$))"},componentScope:{enum:["stage","parent"]}},additionalProperties:false});
test("neutral option cases preserve unowned flags and reject incomplete pairs", () => {
  for (const row of fixture.options) {
    if (row.expected === null) expect(() => parseNativeOriginArgsV1(row.args)).toThrow();
    else expect(parseNativeOriginArgsV1(row.args)).toEqual(row.expected);
  }
});
test("request mapping matches independent URL and schema oracle", () => {
  const request = {root:"stage",pagesRoot:"pages",mount:"/candidate/"};
  for (const row of fixture.paths) {
    if (row.scope === null) { expect(() => resolveNativeOriginRequestV1(request,row.path)).toThrow(); continue; }
    const result = resolveNativeOriginRequestV1(request,row.path);
    expect(valid(result),JSON.stringify(valid.errors)).toBe(true);
    const parsed = new URL(row.path,"https://example.invalid/");
    const candidate = parsed.pathname.startsWith("/candidate/");
    const relative = decodeURIComponent(candidate ? parsed.pathname.slice("/candidate/".length) : parsed.pathname.slice(1)) || "index.html";
    expect(result).toEqual({directory:candidate ? "stage" : "pages",file:relative,componentScope:candidate ? "stage" : "parent"});
    expect(result.componentScope).toBe(row.scope);
    expect(result.file).toBe(row.file);
  }
  expect(resolveNativeOriginRequestV1({root:"stage",pagesRoot:null,mount:"/"},"/")).toEqual({directory:"stage",file:"index.html",componentScope:"stage"});
});
