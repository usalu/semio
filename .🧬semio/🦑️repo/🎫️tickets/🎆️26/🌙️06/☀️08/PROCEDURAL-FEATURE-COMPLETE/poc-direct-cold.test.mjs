import { test } from "bun:test";
import assert from "node:assert/strict";
import Ajv from "ajv";
import { JSDOM } from "jsdom";
import fixture from "./poc-direct-cold-fixture.json" with { type: "json" };
import { createSmokePageV1, observeNoControllerV1, directColdScopeV1 } from "./poc-direct-cold.mjs";
import { parseSmokeArgs } from "./poc-smoke-options.mjs";

test("direct-cold option preserves default and allocates an isolated blocked-worker context", async () => {
  assert.equal(parseSmokeArgs(["trial"]).directCold,false);
  assert.equal(parseSmokeArgs(["trial","--direct-cold","--retention"]).directCold,true);
  const calls=[], page={};
  const browser={newPage:async options=>(calls.push(["page",options]),page),newContext:async options=>(calls.push(["context",options]),{newPage:async ()=>(calls.push(["context-page"]),page)})};
  assert.equal(await createSmokePageV1(browser,false),page);
  assert.deepEqual(calls.splice(0),[["page",{locale:"en-US"}]]);
  assert.equal(await createSmokePageV1(browser,true),page);
  assert.deepEqual(calls,[["context",{locale:"en-US",serviceWorkers:"block"}],["context-page"]]);
});

test("controller observations fail closed and match neutral schema", async () => {
  const valid=new Ajv().compile({type:"object",required:["supported","controller","accepted"],additionalProperties:false,properties:{supported:{type:"boolean"},controller:{type:["string","null"]},accepted:{type:"boolean"}},oneOf:[{properties:{supported:{const:true},controller:{type:"null"},accepted:{const:true}}},{properties:{supported:{const:true},controller:{type:"string"},accepted:{const:false}}},{properties:{supported:{const:false},controller:{type:"null"},accepted:{const:false}}}]});
  const scope=directColdScopeV1(); for(const key of ["mode","serviceWorkers","httpCache","offlineReadiness"])assert.equal(scope[key],fixture[key]);
  for(const row of fixture.controllerCases){
    assert(valid(row));
    const observations=[], page={evaluate:async()=>({supported:row.supported,controller:row.controller})};
    if(row.accepted) await observeNoControllerV1(page,"navigation",observations,11);
    else await assert.rejects(observeNoControllerV1(page,"navigation",observations,11));
    assert.deepEqual(observations,[{stage:"navigation",elapsedMs:11,supported:row.supported,controller:row.controller}]);
  }
});


test("browser-side controller reader observes the independent DOM service-worker state", async () => {
  const dom=new JSDOM("",{url:"http://127.0.0.1:8000/",runScripts:"outside-only"});
  const worker={controller:null};
  Object.defineProperty(dom.window.navigator,"serviceWorker",{value:worker,configurable:true});
  const page={evaluate:async fn=>dom.window.eval(`(${fn.toString()})()`)};
  const observations=[];
  await observeNoControllerV1(page,"navigation",observations,1);
  worker.controller={scriptURL:"http://127.0.0.1:8000/sw.js"};
  await assert.rejects(observeNoControllerV1(page,"later",observations,2));
  assert.equal(observations[0].controller,null);
  assert.equal(new URL(observations[1].controller).pathname,"/sw.js");
  dom.window.close();
});
