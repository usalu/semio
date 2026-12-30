import assert from "node:assert/strict";
import { installedFirefoxExecutableV1, withNativeFirefoxV1 } from "./firefox-native.ts";
import { dirname, join, resolve } from "node:path";
const workspace = process.cwd();
const { browserSupportV1, unsupportedBrowserScriptV1, UNSUPPORTED_BROWSER_TEXTS_V1 } =
  await import(join(workspace, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️packed/🪟️notice/🟦️.ts"));
const wasm = Uint8Array.of(
  0,97,115,109,1,0,0,0, 1,5,1,96,0,1,127,
  2,14,1,3,101,110,118,6,97,110,115,119,101,114,0,0,
  3,2,1,0, 7,7,1,3,114,117,110,0,1, 10,6,1,4,0,16,0,11,
);
const executable = process.argv[2] ?? installedFirefoxExecutableV1();
const generated = resolve(dirname(import.meta.path), "../🗑️generated");
const server = Bun.serve({ hostname: "127.0.0.1", port: 0, fetch(request) {
  const url = new URL(request.url);
  if (url.pathname === "/probe.wasm") return new Response(wasm, {headers: {"content-type": "application/wasm"}});
  const language = url.pathname === "/de" ? "de-DE" : "en-US";
  const forceMissing = url.searchParams.has("missing") ? 'Object.defineProperty(WebAssembly,"Suspending",{value:undefined});' : "";
  return new Response('<!doctype html><meta charset=utf-8><script>Object.defineProperty(navigator,"languages",{value:[' +
    JSON.stringify(language) + ']});' + forceMissing + unsupportedBrowserScriptV1() + '</script><main>Capability probe</main>', {
    headers: {"content-type": "text/html; charset=utf-8"},
  });
}});
try {
  await withNativeFirefoxV1(generated, executable, async ({command, version}) => {
    const visit = async (context: string, lang: string, search = "") => {
      await command("browsingContext.navigate", {context,url:new URL("/" + lang + search, server.url).href,wait:"complete"});
      const capability = await command<{type:string;result:{value:string}}>("script.evaluate", {target:{context}, awaitPromise:true, expression:
        "(async()=>{" +
        "const support=(" + browserSupportV1.toString() + ")(window);" +
        "const alert=document.querySelector('[data-semio=unsupported-browser] p');" +
        "const module=await WebAssembly.compileStreaming(fetch('/probe.wasm'));" +
        "let value=null;if(WebAssembly.Suspending&&WebAssembly.promising){" +
        "const instance=await WebAssembly.instantiate(module,{env:{answer:new WebAssembly.Suspending(async()=>40+await Promise.resolve(2))}});" +
        "value=await WebAssembly.promising(instance.exports.run)();}" +
        "return JSON.stringify({support,value,alert:alert?.textContent??null,lang:alert?.lang??null});})()",
      });
      assert.equal(capability.type,"success",JSON.stringify(capability));
      return JSON.parse(capability.result.value);
    };
    for (const language of ["en","de"] as const) {
      const {context} = await command<{context:string}>("browsingContext.create", {type:"tab"});
      try {
        const real = await visit(context,language);
        if (real.support === "none") {
          assert.equal(real.alert,UNSUPPORTED_BROWSER_TEXTS_V1[language]);
          assert.equal(real.lang,language);
        } else {
          assert.equal(real.value,42);
          assert.equal(real.alert,null);
        }
        const missing = await visit(context,language,"?missing=1");
        assert.deepEqual(missing,{support:"none",value:null,alert:UNSUPPORTED_BROWSER_TEXTS_V1[language],lang:language});
        console.log(JSON.stringify({engine:"firefox",version:version,language,...real}));
      } finally { await command("browsingContext.close",{context}); }
    }
  });
} finally { await server.stop(true); }
