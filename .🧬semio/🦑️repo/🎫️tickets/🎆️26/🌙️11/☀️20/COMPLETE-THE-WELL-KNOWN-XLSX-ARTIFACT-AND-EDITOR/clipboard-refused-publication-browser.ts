import assert from "node:assert/strict";
import {join} from "node:path";
import {root, session} from "./e2e-harness.ts";

const engine = join(root,"🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine");
const source = join(engine,"🧱️elements/🛠️ShellHelpers/🪟️window-panes/📋️clipboard-activation/🟦️.ts");
const javascript = new Bun.Transpiler({loader:"ts"}).transformSync(await Bun.file(source).text());
const fixture = await Bun.file(join(engine,"🧪️tests/🧫️fixtures/♿️editable-controls/clipboard-after-refusal.json")).json();
const server = Bun.serve({hostname:"127.0.0.1",port:0,fetch(request) {
  if (new URL(request.url).pathname === "/clipboard.js") return new Response(javascript,{headers:{"Content-Type":"text/javascript"}});
  return new Response("<!doctype html><title>Clipboard verification</title>",{headers:{"Content-Type":"text/html"}});
}});
const s = await session("en",server.url.href,join(import.meta.dir,"🗑️generated","e2e","clipboard-refused-publication"));
try {
  await s.page.context().grantPermissions(["clipboard-read","clipboard-write"],{origin:server.url.origin});
  await s.page.goto(server.url.href);
  const outcome = await s.page.evaluate(async ({retainedText, cases}) => {
    const router = await import("/clipboard.js");
    const clipboard = navigator.clipboard;
    const original = await clipboard.read();
    const retained = {schema:"stdio.xlsx.clipboard.typed-range",dslText:retainedText};
    const write = clipboard.write.bind(clipboard);
    const writeText = clipboard.writeText.bind(clipboard);
    const methods = ["write","writeText"] as const;
    const previous = methods.map(method => Object.getOwnPropertyDescriptor(clipboard,method));
    const normalize = (text: string) => text.replace(/\r\n?/g,"\n");
    try {
      const results = [];
      for (const row of cases.filter((row: {readBefore:boolean})=>row.readBefore)) {
        await writeText(row.before);
        for (const method of methods) Object.defineProperty(clipboard,method,{configurable:true,value:async()=>{throw new DOMException("Test write refusal","NotAllowedError");}});
        let published: boolean;
        try { published = await router.writeSystemClipboardText(retained); }
        finally {
          methods.forEach((method,index) => previous[index]
            ? Object.defineProperty(clipboard,method,previous[index]!)
            : Reflect.deleteProperty(clipboard,method));
        }
        if (row.after !== row.before) await writeText(row.after);
        const observed = await router.readSystemClipboardSnapshot();
        const routed = router.routePasteFragment(retained,observed.text,observed.identity);
        results.push({published, retained:routed === retained, expectedRetained:row.retained,
          externalMatch:routed === retained || normalize(routed.dslText) === normalize(row.after)});
      }
      return results;
    } finally {
      if (original.length) await write(original);
      else await writeText("");
    }
  },fixture);
  assert.equal(outcome.length,2);
  assert.ok(outcome.every(row=>!row.published && row.retained===row.expectedRetained && row.externalMatch),JSON.stringify(outcome));
  console.log("Chromium system clipboard retained the unchanged copy and accepted the external replacement after refusal");
} finally {
  await s.browser.close();
  server.stop(true);
}
