import { test, expect } from "bun:test";
import { createHash } from "node:crypto";
import { mkdtemp, mkdir, readFile, realpath, rm, symlink, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { JSDOM } from "jsdom";
import Ajv from "ajv";
import { packStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🟦️.ts";
import sourceCases from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/📦️pack/🧪️tests/🧫️fixtures/artifact-source.json" with { type: "json" };

const valid = new Ajv().compile({ type: "object", required: ["owner","files","cases"], properties: { owner: { type: "string", minLength: 1 }, files: { type: "array", minItems: 2, uniqueItems: true, items: { type: "string" } }, cases: { type: "array", minItems: 5 } }, additionalProperties: false });
test("fixture is finite and names the exact owned inputs", () => { expect(valid(sourceCases)).toBe(true); expect(sourceCases.files).toEqual(["a/entry.js","index.html"]); });

async function folder(body: (source: string, out: string) => Promise<void>) {
 const work = await realpath(await mkdtemp(join(process.env.SEMIO_TEST_ARTIFACT_DIR!, "custody-"))), source = join(work, "src"), out = join(work, "out");
 try { await mkdir(source); await body(source, out); } finally { await rm(work, { recursive: true, force: true }); }
}
const html = "<html><body><script type=\"module\" src=\"/a.js\"></script></body></html>";
async function make(source: string) {
 await writeFile(join(source, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: "fixture:site", files: ["a.js","b.js","index.html"] }));
 await writeFile(join(source, "a.js"), "export const a=1;");
 await writeFile(join(source, "b.js"), "export const b=1;");
 await writeFile(join(source, "index.html"), html);
}
test("changed bytes are refused even if the source would be restored after the read", async () => folder(async (source,out) => {
 await make(source); let attempted = false;
 const work = packStaticSite({ source, out, sourceArtifactOwner: "fixture:site", progress: ({path}) => { if(path==="a.js") { require("node:fs").writeFileSync(join(source,"b.js"),"export const b=2;"); attempted = true; } if(path==="b.js") require("node:fs").writeFileSync(join(source,"b.js"),"export const b=1;"); } });
 await expect(work).rejects.toThrow("changed"); expect(attempted).toBe(true);
}));
test("actual packed bytes match the admitted source and resolve the page entry", async () => folder(async (source,out) => {
 await make(source); const expected = createHash("sha256").update(await readFile(join(source,"b.js"))).digest("hex");
 const manifest = await packStaticSite({source,out,sourceArtifactOwner:"fixture:site"});
 const packed = await readFile(join(out,"b.js"),"utf8");
 expect(packed.endsWith("export const b=1;")).toBe(true);
 expect(createHash("sha256").update(packed.slice(packed.lastIndexOf("export const b=1;"))).digest("hex")).toBe(expected);
 const dom = new JSDOM(html,{url:"https://fixture.invalid/"}); try { expect(manifest.entries).toEqual([new URL(dom.window.document.querySelector("script")!.src).pathname]); } finally { dom.window.close(); }
}));
test("a symlink cannot impersonate an admitted regular file", async () => folder(async (source,out) => {
 await make(source); await rm(join(source,"b.js")); await symlink(join(source,"a.js"),join(source,"b.js"));
 await expect(packStaticSite({source,out,sourceArtifactOwner:"fixture:site"})).rejects.toThrow();
}));

test("changed owner marker is refused at final recheck", async () => folder(async (source,out) => {
 await make(source);
 await expect(packStaticSite({source,out,sourceArtifactOwner:"fixture:site",progress: ({path}) => { if(path==="a.js") require("node:fs").writeFileSync(join(source,".semio-artifact.json"),JSON.stringify({version:1,owner:"other",files:["a.js","b.js","index.html"]})); }})).rejects.toThrow("changed");
}));
test("a cancelled admission rejects with the original reason", async () => folder(async (source,out) => {
 await make(source); const stop = new AbortController(), reason = Error("cancelled by caller"); stop.abort(reason);
 await expect(packStaticSite({source,out,sourceArtifactOwner:"fixture:site",signal:stop.signal})).rejects.toBe(reason);
}));
