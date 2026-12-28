import { expect, test } from "bun:test";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { publishStaticSite } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🟦️.ts";
import fixture from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🧪️tests/🧫️fixtures/🔣️.json" with {type:"json"};
import { checkFormsPocBuildReceipt, formsPocSource } from "./forms-poc.ts";
import { checkRetainedPocName, requireUnchangedPoc, verifyRetainedPoc } from "./forms-poc-rerun.ts";
import Ajv from "ajv";
import { loadDevContribution, resolveDevContributionFile } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧩️contribution/📥️loading/🟦️.ts";
import { siteEngineEnvironmentV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🧩️engines/🟦️.ts";
import siteSchema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json" with {type:"json"};
import pagesSites from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json" with {type:"json"};

test("Forms has an owned static site for its full and scoped browser builds", async () => {
 const row = { devContribution: "✏️s/🧑‍💻dev/🎭️variants/📋️forms/🧬️schema/🔣️.json" };
 const contribution = loadDevContribution(process.cwd(), row);
 expect(contribution?.site).toBeDefined();
 if (!contribution?.site) throw new Error("Missing Forms site declaration");
 const siteFile = resolveDevContributionFile(process.cwd(), contribution.site, contribution.ownerRoot);
 const site = JSON.parse(await readFile(siteFile, "utf8"));
 const ajv = new Ajv().addKeyword("x-semio-host-limits");
 const validate = ajv.compile(siteSchema);
 expect({valid:validate(site),errors:validate.errors}).toEqual({valid:true,errors:null});
 expect(site.engines).toEqual(pagesSites.forms.engines);
 expect(site.staticLocalStorage).toBe(true);
 expect(site.editors.map(({variant}: {variant:string}) => variant)).toEqual(["forms"]);
 expect(siteEngineEnvironmentV1(site,{}).SEMIO_SITE_ENGINES).toBe("editor,graph");
 expect(siteEngineEnvironmentV1(site,{SEMIO_SITE_ENGINES:"editor"}).SEMIO_SITE_ENGINES).toBe("editor");
 for (const asset of [site.icon,...site.editors.map(({picture}: {picture:string}) => picture)]) {
  expect(await readFile(join(dirname(siteFile), asset), "utf8")).toContain("<svg");
 }
});

test("POC accepts only the selected successful Forms build-only receipt", () => {
 const id = "20261227T012345678Z-123-abc";
 const command = "repo tools exec --light bun -- ./.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/FORMS-PLUGIN-END-TO-END/current-forms-release.ts " + id + " 20261227T012345678Z-124-def";
 const row = {id, state:"finished", exitCode:0, command};
 const stage = "Starting Forms static React build\n";
 const bundle = "Bundling os-dev:forms:react\n";
 const output = stage + bundle + "FORMS_FULL_BUILD_V1 " + "a".repeat(64) + "\n";
 expect(checkFormsPocBuildReceipt(id,row,output)).toBe(true);
 expect(() => checkFormsPocBuildReceipt(id,row,stage)).toThrow();
 expect(() => checkFormsPocBuildReceipt(id,row,stage+bundle+"FORMS_FULL_BUILD_V1 invalid\n")).toThrow();
 expect(() => checkFormsPocBuildReceipt(id,row,"")).toThrow();
 expect(() => checkFormsPocBuildReceipt(id,row,output+"Starting packed Forms Chromium acceptance and Pages staging")).toThrow();
 expect(checkFormsPocBuildReceipt(id,{...row,state:"running"})).toBe(false);
 for (const bad of [{...row,id:"other"},{...row,exitCode:1},{...row,state:"failed"},{...row,command:"repo unrelated"},{...row,command:"repo different.ts"}]) expect(() => checkFormsPocBuildReceipt(id,bad,output)).toThrow();
 expect(() => checkFormsPocBuildReceipt("../wrong",row)).toThrow();
});

test("scoped preview and full Forms receipts select different owned products", () => {
 const id = "20261227T012345678Z-123-abc";
 const row = {id, state:"finished", exitCode:0, command:"repo tools exec --light bun -- ./current-forms-release.ts one two three four"};
 const full = "Starting Forms static React build\n";
 const preview = "Starting Forms static React preview\n";
 expect(checkFormsPocBuildReceipt(id,row,preview)).toBe(true);
 expect(() => checkFormsPocBuildReceipt(id,row,full+preview)).toThrow();
 expect(formsPocSource(".", full)).toBe(join(".cache/b/p/m/vite/release/3d6a3c083a25e189/out"));
 expect(formsPocSource(".", preview)).toBe(join(".cache/b/p/m/vite/release/1abd21967db726bb/out"));
});

test("retained POC retry requires one safe work directory and no publication changes", () => {
 expect(checkRetainedPocName("p-aB0123")).toBe("p-aB0123");
 for (const name of ["", "p-../x", "../p-aB0123", "p-aB0123/x", "p-aB0123\\x", "p-aB0123."]) expect(() => checkRetainedPocName(name)).toThrow();
 expect(() => requireUnchangedPoc({write:[],replace:[],remove:[],unchanged:["index.html"]})).not.toThrow();
 for (const field of ["write","replace","remove"] as const) expect(() => requireUnchangedPoc({write:[],replace:[],remove:[],unchanged:[],[field]:["index.html"]})).toThrow();
});

test("retained package is revalidated by the real publisher and never changed", async () => {
 const generated=join(import.meta.dir,"🗑️generated"); await mkdir(generated,{recursive:true});
 const work=await mkdtemp(join(generated,"p-")), source=join(work,"b"), target=join(work,"v");
 const put=async(path:string,contents:string)=>{await mkdir(dirname(path),{recursive:true});await writeFile(path,contents);};
 try {
  await put(join(source,"index.html"),fixture.index);
  await put(join(source,"assets/app-1a2b.js"),fixture.first["assets/app-1a2b.js"]);
  for(const [path,value] of Object.entries(fixture.checkout)) await put(join(target,path),value);
  const input={source,target,site:fixture.site,image:Uint8Array.of(1)};
  await publishStaticSite(input);
  const before=await readFile(join(target,"index.html"),"utf8");
  await verifyRetainedPoc(input);
  expect(await readFile(join(target,"index.html"),"utf8")).toBe(before);
  await put(join(source,"assets/app-1a2b.js"),"changed");
  await expect(verifyRetainedPoc(input)).rejects.toThrow();
  expect(await readFile(join(target,"index.html"),"utf8")).toBe(before);
  await put(join(source,"assets/app-1a2b.js"),fixture.first["assets/app-1a2b.js"]);
  await put(join(target,"index.html"),"tampered");
  await expect(verifyRetainedPoc(input)).rejects.toThrow();
  expect(await readFile(join(target,"index.html"),"utf8")).toBe("tampered");
 } finally {await rm(work,{recursive:true,force:true});}
});
