import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
const root=resolve("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened"),port=resolve(root,"🟦️.ts"),adapter=resolve(root,"🔒️adapter/🟦️.ts"),tests=resolve(root,"🧪️tests/🟦️.ts");
const read=(path:string,pin:string)=>{const s=readFileSync(path,"utf8");if(createHash("sha256").update(s).digest("hex")!==pin)throw Error("opened text preimage changed: "+path);return s;};
const replace=(s:string,a:string,b:string)=>{if(s.split(a).length!==2)throw Error("opened text anchor: "+a);return s.replace(a,b);};
let a=read(port,"30372b24fdf4a8e9b5d715c96f65b10a31d56dfa54251bc130d03dcf2e069e3a"),b=read(adapter,"ec349fd48c15b34c8b6fa7846622d6d439d0e18e626278d95238947ed2213400");
a=replace(a,'  click(selector: string): Promise<void>;','  fillText(selector: string, value: string): Promise<void>;\n  readValue(selector: string): Promise<string>;\n  click(selector: string): Promise<void>;');
b=replace(b,'    async click(selector) { check();',`    async fillText(selector, value) {
      check();
      if (typeof value !== "string" || value.length > policy.maxValueChars) throw Error("Value exceeds its bound");
      const target = await one(selector);
      await target.evaluate(node => {
        if (!(node instanceof HTMLTextAreaElement || node instanceof HTMLInputElement && ["text", "search", "email", "url", "tel"].includes(node.type)) || node.disabled || node.readOnly) throw Error("Text fill requires an editable text control");
      }, undefined, { timeout: policy.selectorTimeoutMs });
      await target.fill(value, { timeout: policy.selectorTimeoutMs });
      check();
    },
    async readValue(selector) {
      check();
      const target = await one(selector);
      const value = await target.evaluate((node, max) => {
        if (!(node instanceof HTMLTextAreaElement || node instanceof HTMLInputElement && ["text", "search", "email", "url", "tel"].includes(node.type))) throw Error("Value read requires a text control");
        if (node.value.length > max) throw Error("Value exceeds its bound");
        return node.value;
      }, policy.maxValueChars, { timeout: policy.selectorTimeoutMs });
      check();
      return value;
    },
    async click(selector) { check();`);
b=replace(b,'    click: selector => track(() => operations.click(selector)),','    fillText: (selector, value) => track(() => operations.fillText(selector, value)),\n    readValue: selector => track(() => operations.readValue(selector)),\n    click: selector => track(() => operations.click(selector)),');
let t=read(tests,"7e3c992607f7639c65ebe802298a3287f4ec61c9f63824afa27b46d446090726");
const mock="census: async () => ({ count: 0, rendered: 0, digest: \"\" }), click: async () => {}";
if(t.split(mock).length!==3)throw Error("opened text mock anchors");
t=t.replaceAll(mock,'census: async () => ({ count: 0, rendered: 0, digest: "" }), fillText: async () => {}, readValue: async () => "", click: async () => {}');
export const updates=new Map([[port,a],[adapter,b],[tests,t]]);
export function register(){const escaped=[port,adapter,tests].map(file=>Array.from(file,ch=>"\\^$.*+?()[]{}|".includes(ch)?String.fromCharCode(92)+ch:ch).join(""));plugin({name:"opened-text-shadow",setup(build){build.onLoad({filter:new RegExp("^(?:"+escaped.join("|")+")$","u")},args=>({contents:updates.get(args.path)!,loader:"ts",resolveDir:dirname(args.path)}));}});}
