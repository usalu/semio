import assert from "node:assert/strict";
import { test } from "bun:test";
import { JSDOM } from "jsdom";
import vectors from "./bim-published-module-url.vectors.json";
import { publishedModuleUrl } from "@semio-tech/framework/assets/published-page";
import { installPublishedPageFetch } from "../../../../../../../🧰️framework/🔨️modules/🖼️assets/🌐️published-page/🟦️.ts";

function withPage(routes: string | null, body: (page: JSDOM["window"]) => void) {
  const page = new JSDOM("",{url:vectors.origin+vectors.base}).window;
  const base = page.document.createElement("meta");
  base.name = "semio-runtime-base";
  base.content = vectors.base;
  page.document.head.append(base);
  if (routes !== null) {
    const route = page.document.createElement("meta");
    route.name = "semio-runtime-assets";
    route.content = routes;
    page.document.head.append(route);
  }
  const descriptors = new Map(["document","location"].map(key=>[key,Object.getOwnPropertyDescriptor(globalThis,key)]));
  try {
    Object.defineProperty(globalThis,"document",{configurable:true,value:page.document});
    Object.defineProperty(globalThis,"location",{configurable:true,value:page.location});
    body(page);
  } finally {
    for (const [key,descriptor] of descriptors) {
      if (descriptor) Object.defineProperty(globalThis,key,descriptor);
      else Reflect.deleteProperty(globalThis,key);
    }
    page.close();
  }
}

test("catalog modules remain absolute and only published same-origin routes acquire the runtime base", () => {
  withPage(JSON.stringify(vectors.routes),page=>{
    for (const {input,expected} of vectors.cases) {
      const expectedUrl = new page.URL(expected);
      assert.equal(publishedModuleUrl(input),expectedUrl.href,input);
    }
  });
});

test("missing and invalid route metadata use the publication's established defaults", () => {
  const input = vectors.origin+"/plugins/bim.mjs";
  withPage(null,()=>assert.equal(publishedModuleUrl(input),vectors.origin+vectors.base+"plugins/bim.mjs"));
  withPage("{",()=>assert.equal(publishedModuleUrl(input),input));
});

test("published asset fetch keeps the same scoped route filtering", () => {
  const descriptor = Object.getOwnPropertyDescriptor(globalThis,"fetch")!;
  const installed = Symbol.for("semio.publishedPageFetch");
  const installation = Object.getOwnPropertyDescriptor(globalThis,installed);
  const calls: string[] = [];
  withPage(JSON.stringify(vectors.routes),()=>{
    try {
      Reflect.deleteProperty(globalThis,installed);
      Object.defineProperty(globalThis,"fetch",{configurable:true,value:(input:RequestInfo | URL)=>{
        calls.push(String(input));
        return Promise.resolve(new Response());
      }});
      installPublishedPageFetch();
      void fetch(vectors.origin+"/plugins/bim.mjs");
      void fetch(vectors.origin+"/api/bim.mjs");
      void fetch(vectors.origin+"/plugins/form",{method:"POST"});
    } finally {
      Object.defineProperty(globalThis,"fetch",descriptor);
      if (installation) Object.defineProperty(globalThis,installed,installation);
      else Reflect.deleteProperty(globalThis,installed);
    }
  });
  assert.deepEqual(calls,[
    vectors.base+"plugins/bim.mjs",
    vectors.origin+"/api/bim.mjs",
    vectors.origin+"/plugins/form",
  ]);
});
