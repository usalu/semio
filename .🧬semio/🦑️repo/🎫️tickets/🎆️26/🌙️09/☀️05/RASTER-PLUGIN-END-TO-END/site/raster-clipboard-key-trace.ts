//! 🔬️ Trace accelerator ownership in the exact R12 shell response.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import type { BrowserContext } from "playwright";

const file = "chunk-CRGEaRyu.js";
const hash = "f197a85e76ebb79131f80aacc85241c0beab8036d8725bcec5c9902fb5df2a72";
const key = (event: string) => `(${event}.key.toLowerCase()==="c"&&(${event}.metaKey||${event}.ctrlKey))`;
const trace = (label: string, args: string) => `if(${key("Te")})console.warn("[CLIPKEY] ${label}",${args});`;
const before = (anchor: string, statement: string): readonly [string, string] => [anchor, statement + anchor];
const hooks: readonly (readonly [string, string])[] = [
  ["s(u),yA(u,d.target)&&r.current(d)", `s(u),${key("d")}&&console.warn("[CLIPKEY] scope",n,Boolean(u),yA(u,d.target),d.defaultPrevented),yA(u,d.target)&&r.current(d)`],
  before("if(Te.defaultPrevented||Te.isComposing||!m)return;const Ke=g??m.app", trace("entry", "Te.defaultPrevented,Te.isComposing,Boolean(m)")),
  before("if(Z5e(Te)&&!bt&&ct===null)return;", trace("focus", "Ke.id,Z5e(Te),ct,et,Ge")),
  before('if(Xe.kind==="native")return;if(Xe.kind!=="continue")', trace("gesture", "Xe.kind")),
  before("for(const gt of Ke.keybindings)if(!(gt.action.action===_h||gt.action.action===Rh))", trace("bindings", 'JSON.stringify(Ke.keybindings.filter(k=>["copy","cut","paste"].includes(k.action.action)).map(k=>[k.keys,t9(k.keys,Mk(k.action.action,k.action.args),E)])),qe.has("mod+c")')),
  before("if(!fg(Te,St)||qe.has(St))continue;", `if(${key("Te")}&&St.endsWith("+c"))console.warn("[CLIPKEY] match",St,gt.action.action,fg(Te,St),qe.has(St));`),
  before('if(Ut.kind==="suppressed")return;if(Ut.kind==="command")', trace("route", "Ut.kind")),
  ["const be=v4(fe.output);", 'const be=v4(fe.output);if(g.action==="copy")console.warn("[CLIPKEY] admitted",String(be?.operation),String(be?.generationValue));'],
  ["const Re=await l(p,h.instanceId,be?.operation);", 'const Re=await l(p,h.instanceId,be?.operation);if(g.action==="copy")console.warn("[CLIPKEY] terminal",Re===null?"none":Re.fault?.fault?.code??"applied");'],
];

export async function installPackedClipboardKeyTraceV1(context: BrowserContext): Promise<void> {
  await context.route(`**/assets/${file}`, async route => {
    const response = await route.fetch();
    const bytes = await response.body();
    assert.equal(createHash("sha256").update(bytes).digest("hex"), hash);
    let code = bytes.toString("utf8");
    for (const [needle, replacement] of hooks) {
      assert.equal(code.split(needle).length, 2, `R12 trace anchor changed: ${needle}`);
      code = code.replace(needle, replacement);
    }
    if (process.env.RASTER_CLIPBOARD_KEY_REPAIR === "1") {
      const shortcut = "ae(()=>Mp(()=>A({...It,args:Lt})))";
      assert.equal(code.split(shortcut).length, 2, "R12 clipboard barrier anchor changed");
      code = code.replace(shortcut, "ae(()=>Mp($.rootRef,()=>A({...It,args:Lt})))");
    }
    const headers = { ...response.headers() };
    delete headers["content-length"];
    delete headers.etag;
    await route.fulfill({ response, headers, body: code });
  }, { times: 1 });
}
