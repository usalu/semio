import { expect, test } from "bun:test";
import { mkdir, mkdtemp, readdir, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { homedir } from "node:os";
import { spawnSync } from "node:child_process";
import { gzipSync } from "node:zlib";
import { sealBimPagesCandidateV1 } from "../pages-install.ts";
import { openCandidate } from "./compact-candidate.mjs";
import fixture from "./pages-receipt-1229.json";
import patterns from "./startup-1228.json";

const generated = join(import.meta.dirname, "..", "🗑️generated");
const finish = join(import.meta.dirname, "finish-1228.mjs");
const hash = (bytes: string) => new Bun.CryptoHasher("sha256").update(bytes).digest("hex");

test("finisher keeps its output fresh and authorizes pinned old trees without copying them", async () => {
  await mkdir(generated, { recursive: true });
  const bundle = await mkdtemp(join(generated, "f"));
  const candidate = bundle + "-out";
  const put = async (path: string, value: string | Buffer) => {
    const destination = join(bundle, path);
    await mkdir(dirname(destination), { recursive: true });
    await writeFile(destination, value);
  };
  try {
    for (const pattern of patterns) {
      const [tree, ...parts] = pattern.split("/");
      const path = [tree!.slice(0, -2), ...parts].join("/").replaceAll("**", "").replaceAll("*", "x");
      const content = path.endsWith(".gz.bin") ? gzipSync(Buffer.from([0, 97, 115, 109, 1, 0, 0, 0])) : "fixture";
      await put(path, content);
    }
    await put("index.html", '<html><body><script type="module" crossorigin src="/🧶️bundles/🟦️-x.js"></script></body></html>');
    await put("renderer-modules/stage.js", "export {};");
    await put("🖼️assets/stage.svg", "<svg/>");
    const directory = "🔌️plugin-modules/🏬️bim/";
    await put(directory + "🧾️receipt.json", JSON.stringify({ schema:"semio.plugin.component-receipt/v1", pluginId:"bim", packageId:"semio:bim", profile:"release", target:"wasm32-wasip2", wasmSha256:fixture.moduleDigest, wasmBytes:8, semanticDescriptorSha256:"1".repeat(64), toolchain:"rustc 1.99.0-nightly (9f36de775bc636c8e88c31a173c2bcb6995956a0)", sourceTreeDigest:"2".repeat(64), provenanceSha256:"3".repeat(64) }, null, 2) + "\n");
    await put(directory + "🧾️transpile.json", JSON.stringify({ rawComponentSha256: fixture.moduleDigest }));
    await put(directory + "🧾️sources.json", "{\"fixture\":true}\n");
    await put(directory + "🔣️.json", "{\"name\":\"fixture\"}\n");
    const checkout = bundle + "-checkout"; await mkdir(checkout);
    const git=(...args:string[])=>{const x=spawnSync("repo",["tools","exec","--light","git","--","-C",checkout,...args],{encoding:"utf8",env:{...process.env,SEMIO_LANGUAGE:"en"}});if(x.status!==0)throw Error(x.stderr);return x.stdout.trim();};
    git("init","-q");
    const asset=Buffer.from("historical asset contents"), full=new Bun.CryptoHasher("sha256").update(asset).digest("hex"), assetPath=fixture.trees[0]!.slice(1)+"old.bin";
    await mkdir(dirname(join(checkout,assetPath)),{recursive:true}); await writeFile(join(checkout,assetPath),asset);
    const committed=JSON.stringify({trees:["/renderer-modules.eeeeeeeeeeeeeeee/"],large:{}});
    for (const [file,body] of Object.entries({"index.html":"committed","storage-worker.js":"worker","release.json":committed})) await writeFile(join(checkout,file),body);
    git("add","-A");git("-c","commit.gpgsign=false","-c","user.name=Fixture","-c","user.email=fixture@example.invalid","commit","-q","-m","fixture");const head=git("rev-parse","--verify","HEAD");
    const previous = JSON.stringify({ trees: fixture.trees, large: { ["/"+assetPath]: full.slice(0,16) } });
    await writeFile(join(checkout,"release.json"),previous);
    const files=[...["index.html","storage-worker.js","release.json"].map(path=>{const value=path==="index.html"?"committed":path==="storage-worker.js"?"worker":previous;return {path,bytes:Buffer.byteLength(value),sha256:hash(value),executable:false};}),{path:assetPath,bytes:asset.length,sha256:full,executable:false}];
    const baseline=JSON.stringify({schema:"bim-pages-checkout/v1",root:checkout,head,currentTrees:fixture.trees.map(x=>x.slice(1,-1)),committedTrees:["renderer-modules.eeeeeeeeeeeeeeee"],files});const baselinePath=bundle+"-baseline.json";await writeFile(baselinePath,baseline);
    const committedPath = bundle + "-committed.json"; await writeFile(committedPath,committed);
    const previousPath = bundle + ".json";
    await writeFile(previousPath, previous);
    const run = async () => {
      const child = Bun.spawn(["repo", "tools", "exec", "--light", "bun", "--", finish, process.cwd(), bundle, candidate, "--previous", previousPath, hash(previous), "--previous", committedPath, hash(committed), "--baseline", baselinePath, hash(baseline), "--checkout", checkout],
        { env: { ...process.env, SEMIO_LANGUAGE: "en" }, stdout: "pipe", stderr: "pipe" });
      const [code, stdout, stderr] = await Promise.all([child.exited, new Response(child.stdout).text(), new Response(child.stderr).text()]);
      return { code, output: stdout + stderr };
    };
    const result = await run();
    expect(result.output).toContain("[site] first visit");
    expect(result.code).toBe(0);
    const view = await openCandidate(candidate), entries = view.entries.map(row => row.path);
    expect((await readdir(candidate)).sort()).toEqual(["manifest.json", "objects"]);
    const pluginTree = entries.find(path => path.includes("/🏬️bim/🧾️receipt.json"))!.split("/")[0];
    const compressed = patterns.filter(pattern => pattern.endsWith(".gz.bin"));
    expect(compressed.length).toBeGreaterThan(0);
    for (const pattern of compressed) {
      const [tree, ...parts] = pattern.split("/");
      const path = [tree!.slice(0, -2), ...parts].join("/").replaceAll("**", "").replaceAll("*", "x");
      const output = entries.find(name => name.endsWith("/" + path.split("/").slice(1).join("/")));
      expect(output).toBeDefined();
      expect(await view.readFile(output!)).toEqual(await Bun.file(join(bundle, path)).bytes());
    }
    for (const name of ["🧾️receipt.json", "🧾️sources.json", "🧾️transpile.json", "🔣️.json"]) expect(await view.readFile(pluginTree + "/🏬️bim/" + name)).toEqual(await Bun.file(join(bundle, directory, name)).bytes());
    const worker = (await view.readFile("storage-worker.js")).toString("utf8");
    for (const tree of fixture.trees) {
      expect(worker).toContain(tree.slice(-17, -1));
      expect(entries.some(path => path.startsWith(tree.slice(1)))).toBe(false);
    }
    expect(worker).toContain(full); expect(worker).toContain(full.slice(0,16));
    const seal = await sealBimPagesCandidateV1(candidate, fixture.moduleDigest);
    expect(seal.files).toBeGreaterThan(20);
    const retry = await run();
    expect(retry.code).not.toBe(0);
    expect((await view.readFile("storage-worker.js")).toString("utf8")).toBe(worker);
    await rm(candidate, { recursive: true, force: true });
    for (const name of ["🧾️receipt.json", "🧾️sources.json", "🧾️transpile.json", "🔣️.json"]) {
      const file = join(bundle, directory, name), original = await Bun.file(file).text();
      await writeFile(file, JSON.stringify({ path: homedir() + "/Documents/semio/private" }));
      const rejected = await run();
      expect(rejected.code).not.toBe(0);
      expect(rejected.output).toContain("Local paths in the site");
      await writeFile(file, original);
    }
  } finally {
    await Promise.all([rm(bundle, { recursive: true, force: true }), rm(candidate, { recursive: true, force: true }), rm(bundle + ".json", { force: true }), rm(bundle + "-committed.json", { force: true }), rm(bundle + "-baseline.json", { force: true }), rm(bundle + "-checkout", { recursive: true, force: true })]);
  }
});
