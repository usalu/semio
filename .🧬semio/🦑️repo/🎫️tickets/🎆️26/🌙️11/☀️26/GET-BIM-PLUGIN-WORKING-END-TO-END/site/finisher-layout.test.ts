import { expect, test } from "bun:test";
import { access, mkdir, mkdtemp, readFile, readdir, rm, writeFile } from "node:fs/promises";
import { basename, dirname, join } from "node:path";
import { gzipSync } from "node:zlib";
import { spawnSync } from "node:child_process";
import patterns from "./startup-1228.json";
import { openCandidate } from "./compact-candidate.mjs";
import { assertBimPageStartHtmlV1, bimPageStartProducerPinV1 } from "../bim-candidate-artifacts.ts";

const generated = join(import.meta.dirname, "..", "🗑️generated"), finish = join(import.meta.dirname, "finish-1228.mjs");
const hash = (bytes: string) => new Bun.CryptoHasher("sha256").update(bytes).digest("hex");
test("finisher preserves raw assets in a fresh candidate and pins both prior releases", async () => {
  await mkdir(generated, { recursive: true }); const bundle = await mkdtemp(join(generated, "fp")), candidate = bundle + "-compact-logical-path-fixture-output", checkout = join(generated, "c" + basename(bundle).slice(2)), previousPaths = [bundle + "-old.json", bundle + "-cur.json"];
  const put = async (path: string, value: string | Buffer) => { const destination = join(bundle, path); await mkdir(dirname(destination), { recursive: true }); await writeFile(destination, value); };
  try {
    for (const pattern of patterns) { const [tree, ...parts] = pattern.split("/"); const path = [tree!.slice(0, -2), ...parts].join("/").replaceAll("**", "").replaceAll("*", "x"); await put(path, path.endsWith(".gz.bin") ? gzipSync(Buffer.from([0,97,115,109,1,0,0,0])) : "fixture"); }
    await put("index.html", '<html><body><script type="module" crossorigin src="/🧶️bundles/🟦️-x.js"></script></body></html>');
    await put("renderer-modules/stage.js", "export {};"); await put("🖼️assets/🖼️images/dynamic.glb", "dynamic mesh");
    const journalPrefix = join(checkout + ".publishing/new", "🖼️assets." + "0".repeat(16), "🖼️images", ".glb").normalize("NFD").length;
    const longName = "x".repeat(254 - journalPrefix) + ".glb";
    const overBudget = "🖼️assets/🖼️images/y" + longName.slice(0, -4) + "long.glb";
    await put(overBudget, "too long for the checkout journal");
    expect(join(bundle, overBudget).normalize("NFD").length).toBeLessThanOrEqual(256);
    await put("🖼️assets/🖼️images/" + longName, "long dynamic mesh");
    const records = ["a", "b"].map(char => JSON.stringify({ trees: [`/🧶️bundles.${char.repeat(16)}/`], large: {} }));
    for (const [index, path] of previousPaths.entries()) await writeFile(path, records[index]!);
    const baselinePath=bundle+"-baseline.json"; await mkdir(checkout);
    const git=(...args:string[])=>{const x=spawnSync("repo",["tools","exec","--light","git","--","-C",checkout,...args],{encoding:"utf8",env:{...process.env,SEMIO_LANGUAGE:"en"}});if(x.status!==0)throw Error(x.stderr);return x.stdout.trim();};
    git("init","-q"); for(const [name,value] of Object.entries({"index.html":"old","storage-worker.js":"worker","release.json":records[0]!})) await writeFile(join(checkout,name),value);
    git("add","-A");git("-c","commit.gpgsign=false","-c","user.name=Fixture","-c","user.email=fixture@example.invalid","commit","-q","-m","fixture"); const head=git("rev-parse","--verify","HEAD");await writeFile(join(checkout,"release.json"),records[1]!);
    const files=[{path:"index.html",value:"old"},{path:"storage-worker.js",value:"worker"},{path:"release.json",value:records[1]!}].map(({path,value})=>({path,bytes:Buffer.byteLength(value),sha256:hash(value),executable:false}));
    const baseline=JSON.stringify({schema:"bim-pages-checkout/v1",root:checkout,head,committedTrees:["🧶️bundles."+"a".repeat(16)],currentTrees:["🧶️bundles."+"b".repeat(16)],files});await writeFile(baselinePath,baseline);
    const args = ["repo", "tools", "exec", "--light", "bun", "--", finish, process.cwd(), bundle, candidate, ...records.flatMap((record, index) => ["--previous", previousPaths[index]!, hash(record)]), "--baseline", baselinePath, hash(baseline), "--checkout", checkout];
    const environment: NodeJS.ProcessEnv = { ...process.env, SEMIO_LANGUAGE: "en" };
    delete environment.SEMIO_PAGES_CHECKOUT;
    const run = async (command = args) => { const child = Bun.spawn(command, { cwd: bundle, env: environment, stdout: "pipe", stderr: "pipe" }); const [code, stdout, stderr] = await Promise.all([child.exited, new Response(child.stdout).text(), new Response(child.stderr).text()]); return { code, output: stdout + stderr }; };
    const missing = [...args]; missing.splice(missing.indexOf("--previous"),3); const absent=await run(missing); expect(absent.code).not.toBe(0); expect(absent.output).toContain("Missing reviewed previous cohort");
    const unpaired=["repo","tools","exec","--light","bun","--",finish,process.cwd(),bundle,candidate,"--baseline",baselinePath,hash(baseline)]; const incomplete=await run(unpaired);expect(incomplete.code).not.toBe(0);expect(incomplete.output).toContain("pinned baseline and checkout");
    const unpairedCheckout=["repo","tools","exec","--light","bun","--",finish,process.cwd(),bundle,candidate,"--checkout",checkout]; expect((await run(unpairedCheckout)).code).not.toBe(0);
    const over = await run();
    expect(over.code).not.toBe(0); expect(over.output).toContain(".publishing/new");
    expect(await access(candidate).then(() => true, () => false)).toBe(false);
    await rm(join(bundle, overBudget));
    const result = await run(); expect(result.code, result.output).toBe(0);
    const view = await openCandidate(candidate), entries = view.entries.map(row => row.path);
    expect((await readdir(candidate)).sort()).toEqual(["manifest.json", "objects"]);
    const asset = entries.find(name => name.startsWith("🖼️assets.") && name.endsWith("/🖼️images/dynamic.glb")); expect(asset).toBeDefined();
    expect((await view.readFile(asset!)).toString("utf8")).toBe("dynamic mesh");
    const longAsset = entries.find(name => name.startsWith("🖼️assets.") && name.endsWith("/" + longName)); expect(longAsset).toBeDefined();
    expect(join(candidate, longAsset!).length).toBeGreaterThan(256); const physical = await view.resolve(longAsset!); expect(physical.length).toBeLessThanOrEqual(256); expect((await view.readFile(longAsset!)).toString("utf8")).toBe("long dynamic mesh");
    const worker = (await view.readFile("storage-worker.js")).toString("utf8"); for (const char of ["a", "b"]) expect(worker).toContain(char.repeat(16));
    expect((await run()).code).not.toBe(0); expect(await readFile(await view.resolve("storage-worker.js"), "utf8")).toBe(worker);
    const wrong = [...args]; wrong[wrong.indexOf("--baseline") + 2] = "0".repeat(64); expect((await run(wrong)).code).not.toBe(0);
    const outside = [...args]; outside[9] = join(bundle, "outside"); expect((await run(outside)).code).not.toBe(0);
    await writeFile(join(checkout,"release.json"),records[0]!);
    const same=JSON.parse(baseline);same.currentTrees=same.committedTrees;same.files=same.files.map((row:any)=>row.path==="release.json"?{...row,bytes:Buffer.byteLength(records[0]!),sha256:hash(records[0]!)}:row);const sameBytes=JSON.stringify(same);await writeFile(baselinePath,sameBytes);
    const sameCandidate=bundle+"-same", sameArgs=["repo","tools","exec","--light","bun","--",finish,process.cwd(),bundle,sameCandidate,"--previous",previousPaths[0]!,hash(records[0]!),"--baseline",baselinePath,hash(sameBytes),"--checkout",checkout];const sameRun=await run(sameArgs);expect(sameRun.code,sameRun.output).toBe(0);await rm(sameCandidate,{recursive:true,force:true});
  } finally { await Promise.all([rm(bundle, { recursive: true, force: true }), rm(candidate, { recursive: true, force: true }), rm(bundle+"-same", { recursive: true, force: true }), rm(checkout, { recursive: true, force: true }), rm(bundle+"-baseline.json", { force: true }), ...previousPaths.map(path => rm(path, { force: true }))]); }
});

test("finisher packages actual Vite output with its startup and dynamic asset paths", async () => {
  await mkdir(generated, { recursive: true });
  const bundle = await mkdtemp(join(generated, "fv")), candidate = bundle + "-out", fixture = join(import.meta.dirname, "vite-fixture"), receiptPath = bundle + "-old.json";
  const run = async (command: string[]) => { const child = Bun.spawn(command, { env: { ...process.env, SEMIO_LANGUAGE: "en" }, stdout: "pipe", stderr: "pipe" }); const [code, stdout, stderr] = await Promise.all([child.exited, new Response(child.stdout).text(), new Response(child.stderr).text()]); return { code, output: stdout + stderr }; };
  const put = async (name: string, value: string | Buffer) => { const target = join(bundle, name); await mkdir(dirname(target), { recursive: true }); await writeFile(target, value); };
  try {
    const built = await run(["repo", "tools", "exec", "--light", "vite", "--", "build", fixture, "--config", join(fixture, "vite.config.mjs"), "--outDir", bundle]); expect(built.code, built.output).toBe(0);
    for (const pattern of patterns.filter(value => !value.startsWith("🧶️bundles.*/"))) { const [tree, ...parts] = pattern.split("/"); const name = [tree!.slice(0, -2), ...parts].join("/").replaceAll("**", "").replaceAll("*", "x"); await put(name, name.endsWith(".gz.bin") ? gzipSync(Buffer.from([0,97,115,109,1,0,0,0])) : "fixture"); }
    await put("renderer-modules/stage.js", "export {};"); await put("🖼️assets/🖼️images/dynamic.glb", "dynamic mesh");
    const receipt = JSON.stringify({ trees: ["/🧶️bundles.aaaaaaaaaaaaaaaa/"], large: {} }); await writeFile(receiptPath, receipt);
    const result = await run(["repo", "tools", "exec", "--light", "bun", "--", finish, process.cwd(), bundle, candidate]); expect(result.code, result.output).toBe(0);
    const view = await openCandidate(candidate), names = view.entries.map(row => row.path), entry = names.find(name => /^🧶️bundles\.[a-f0-9]{16}\/entry-.*\.js$/u.test(name)); expect(entry).toBeDefined();
    const folder = entry!.split("/")[0]!; expect((await readdir(candidate)).sort()).toEqual(["manifest.json", "objects"]);
    await assertBimPageStartHtmlV1(await view.readFile("index.html"),bimPageStartProducerPinV1());
    const index = (await view.readFile("index.html")).toString("utf8"); expect(index).toContain(folder); expect(index).not.toContain("/assets/");
    const script = (await view.readFile(entry!)).toString("utf8"); expect(script).toContain(folder + "/chunk-"); expect(script).toContain('import("./chunk-');
    const image = names.find(name => name.startsWith("🖼️assets.") && name.endsWith("/🖼️images/dynamic.glb")); expect(image).toBeDefined(); expect((await view.readFile(image!)).toString("utf8")).toBe("dynamic mesh");
    await put("config.json", '{"url":"/assets/unknown.svg"}'); const bad = bundle + "-bad";
    const refused = await run(["repo", "tools", "exec", "--light", "bun", "--", finish, process.cwd(), bundle, bad]); expect(refused.code).not.toBe(0); expect(refused.output).toContain("outside the normalizer"); expect(await access(bad).then(() => true, () => false)).toBe(false);
  } finally { await Promise.all([rm(bundle, { recursive: true, force: true }), rm(candidate, { recursive: true, force: true }), rm(receiptPath, { force: true })]); }
}, 20000);


test("older finisher rejects a historical prefix before mutating its output", async () => {
 await mkdir(generated,{recursive:true});const root=await mkdtemp(join(generated,"fl")),output=join(root,"out"),bundle=join(root,"bundle");await mkdir(output);await mkdir(bundle);
 const descriptor=JSON.stringify({trees:["/🧶️bundles.aaaaaaaaaaaaaaaa/"],large:{"/🧶️bundles.aaaaaaaaaaaaaaaa/asset":"a".repeat(16)}});await writeFile(join(output,"release.json"),descriptor);await writeFile(join(output,"sentinel"),"unchanged");
 try {const child=Bun.spawn(["repo","tools","exec","--light","bun","--",join(import.meta.dirname,"finish.mjs"),process.cwd(),bundle,output],{env:{...process.env,SEMIO_LANGUAGE:"en"},stdout:"pipe",stderr:"pipe"});const [code,err]=await Promise.all([child.exited,new Response(child.stderr).text()]);expect(code).not.toBe(0);expect(err).toContain("verified full digests");expect(await readFile(join(output,"sentinel"),"utf8")).toBe("unchanged");expect(await readFile(join(output,"release.json"),"utf8")).toBe(descriptor);} finally {await rm(root,{recursive:true,force:true});}
});
