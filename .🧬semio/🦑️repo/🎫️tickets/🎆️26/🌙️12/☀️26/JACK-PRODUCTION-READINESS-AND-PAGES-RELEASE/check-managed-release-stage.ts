import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, readFile, readdir } from "node:fs/promises";
import { join, relative, sep } from "node:path";
import { withStageOverlayV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🟦️.ts";

const root = process.cwd();
const ticket = import.meta.dirname;
const id = process.argv[2] ?? "lf";
const combined = id === "mn" || id === "mw";
assert(id === "lf" || id === "lh" || id === "lo" || id === "lr" || id === "lv" || id === "me" || combined);
const directory = join(ticket, "🗑️generated", id), tree = join(directory, "tree");
const stageBytes = await readFile(join(directory,"stage.json"));
const hash = (bytes: Uint8Array) => createHash("sha256").update(bytes).digest("hex");
assert.equal(hash(stageBytes), id === "mw" ? "f599dc53b2108a6078f0984062b4ddb4f366198ed74289055b5e87874d8f7639" : id === "mn" ? "0fc151797ff36e37509396f17c64c38f79c7134de9fd8b4c5cb2f2445924980f" : id === "me" ? "0c6b19b70e034d0cab91bfeac02725708d50a6355060156e8a0ade829680866e" : id === "lv" ? "0c6d6ccd6b9199a1f45f92d29828844272530608b5117bb250ee0bd8aae7e8a9" : id === "lr" ? "a939e5d0a358b681621e9890eb66ac2f833099e0d1e40259608be1be79d1cb47" : id === "lo" ? "14e16313d575bee46f534ffde675b05829c5a8a3ffdd6d7c33599c670e429df8" : id === "lh" ? "a5bf5b6e8aba415c3f5c08d87a7ed4d69a344489278e79252176957818a30b4b" : "c34c2e4326ebccaeaa3dedc62d874ea10b88c68d588e269fe10a9c713d5dbc00");
const stage = JSON.parse(stageBytes.toString("utf8"));
const files = (await readdir(tree, { recursive:true, withFileTypes:true }))
  .filter(entry => entry.isFile())
  .map(entry => relative(tree,join(entry.parentPath,entry.name)).split(sep).join("/"));
assert.equal(files.length,id === "mw" ? 100 : id === "mn" ? 104 : id === "me" ? 88 : id === "lv" ? 38 : id === "lr" ? 78 : id === "lo" ? 72 : id === "lh" ? 67 : 70);
assert.equal(stage.deletes.length,combined ? 6 : id === "me" ? 4 : id === "lv" ? 3 : 5);
const pins = await Promise.all(files.map(async file => [file, hash(await readFile(join(tree,file)))] as const));
const peerPins: Array<[string,string]> = [];
if (id === "mw") {
  const receipt = await readFile(join(ticket,"🗑️generated","mv-receipt.json"));
  assert.equal(hash(receipt),"48bff8c5962d93fd4ef206e344099b2783246fbc99e4465c44948f60d6e7a4c9");
  peerPins.push(...Object.entries<string>(JSON.parse(receipt.toString("utf8")).omittedLive));
}
const verify = async (directory: string) => {
  for (const [file, sha] of peerPins) {
    assert.equal(hash(await readFile(join(root,file))),sha,file);
    assert.equal(hash(await readFile(join(directory,file))),sha,file);
  }
  for (const [file, sha] of pins) {
    assert.equal(hash(await readFile(join(tree,file))),sha,file);
    assert.equal(hash(await readFile(join(directory,file))),sha,file);
  }
  for (const file of stage.deletes) await assert.rejects(lstat(join(directory,file)), { code:"ENOENT" }, file);
};
const paths = [
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️site/🧪️tests",
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️site/📦️publication/🧪️tests",
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-tools/🧪️tests",
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌱️birth/🌐️browser/🧪️tests",
  "✏️s/🧑‍💻dev/🎭️variants/🔱️trinity/🧪️tests/🪟️site",
  "✏️s/🧑‍💻dev/🎭️variants/🔱️trinity/🧪️tests/❄️cold-vite",
  id !== "lf" ? "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/🧪️tests/site-proof.test.ts" : "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📦️model/📸️local-site-proof/🧪️tests",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🧪️tests/proof.test.ts",
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🧪️tests/hash.test.ts",
  "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🌐️vite/🧪️tests/publish.test.ts",
];

if(combined || id === "me" || id === "lr" || id === "lo")paths.push("🧰️framework/🔨️modules/✍️editor/🧪️tests/span.test.ts");

if(combined || id === "me" || id === "lr")paths.push("🧰️framework/🔨️modules/🖼️canvas/🧪️tests/text-boundary.test.ts");

if(id==="me" || combined)paths.push("🧰️framework/🔨️modules/✍️editor/🧪️tests/frame-lines.test.ts","🧰️framework/🔨️modules/🖼️canvas/🧪️tests/label-hit.test.ts");
if(id==="lv" || id==="me" || combined)paths.push("🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🧪️tests/local-site.test.ts");

if(combined)paths.push("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🌐️browser-site/🧪️tests","🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧪️tests/🟦️.ts");

const signal = new AbortController();
const interrupt = () => signal.abort();
process.once("SIGINT",interrupt);
process.once("SIGTERM",interrupt);
try {
  await withStageOverlayV1({ root,directory,files:[],language:"en",environment:process.env,notice:console.log,signal:signal.signal },{},async overlay => {
    await verify(overlay);
    console.log("Exact managed release overlay " + overlay);
    const run = async (args:string[])=>{
      const child = Bun.spawn(["repo","tools","exec","--light","bun","--",...args],{
        cwd:root,stdin:"ignore",stdout:"inherit",stderr:"inherit",signal:signal.signal,env:{...process.env,JACK_PUBLICATION_OVERLAY:overlay},
      });
      const status = await child.exited;
      await verify(overlay);
      assert.equal(status,0,args[0]+" failed");
    };
    await run(["test","--cwd",overlay,...paths.map(file=>"./"+((id==="lv"||id==="me"||combined)?file.replace("/🧪️tests/proof.test.ts","/🧪️tests/native.test.ts"):file))]);
    if(combined){
      await run(["test","--preload",join(ticket,"mn-overlay-preload.ts"),...["mf-preview.test.ts","mf-frozen.test.ts","mf-source.test.ts","mf-session.test.ts","mf-route.test.ts","browser-site-observer.test.ts","current-lock-recovery.test.ts","promote-accepted-jack-site.test.ts"].map(name=>join(ticket,name))]);
      await run([join(ticket,"fresh-editor-preflight-test.ts")]);
      await run([join(overlay,"🏢️semio-tech/🔣️jack/🧪️tests/reference.mjs")]);
    }
    if(id!=="lf")await run([join(ticket,"check-current-site-proof.ts"),overlay]);
    if(id==="lr")await run([join(ticket,"prepare-jack-landing.ts"),"--pin",overlay]);
  });
} finally {
  process.removeListener("SIGINT",interrupt);
  process.removeListener("SIGTERM",interrupt);
}
