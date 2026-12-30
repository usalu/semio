import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { join } from "node:path";
import { projectPdfPlayground } from "./pdf-playground-projection.mjs";
import { readGeneratedCatalogProjection } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/📖️catalog-view/🟦️.ts";
import { renderPlaygroundSessionTypeScript } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🎮️playground/🧭️session/🟦️.ts";
const read = p => JSON.parse(readFileSync(p,"utf8"));
const fixtures=read(new URL("./pdf-playground-cases.json",import.meta.url));
const Ajv=createRequire(process.cwd()+"/package.json")("ajv"), validate=new Ajv().compile(read(new URL("./pdf-playground.schema.json",import.meta.url)));
assert.ok(validate(fixtures),JSON.stringify(validate.errors));
const catalog=readGeneratedCatalogProjection("✏️s/🧑‍💻dev/🧩️catalog/🤖️generated");
const authority=read("✏️s/🧑‍💻dev/🎭️variants/📘️stdio-pdf/🧬️schema/🔣️.json").prototypeComponent;
const variant="stdio-pdf-1-7";
for (const c of fixtures.cases) {
  const view={...catalog,playgrounds:catalog.playgrounds.map(row=>row.variant===variant?{...row,viewerPath:c.path}:row)};
  if(c.expected==="reject"){assert.throws(()=>projectPdfPlayground(view,c.descriptor,authority,variant),undefined,c.id);continue;}
  const projection=projectPdfPlayground(view,c.descriptor,authority,variant), row=projection.playgrounds.find(row=>row.variant===variant);
  assert.equal(row.viewerPath,c.expected==="keep"?c.path:undefined,c.id);
  const session=renderPlaygroundSessionTypeScript(variant,projection);
  assert.ok(session.includes(JSON.stringify(row.app)),c.id+" session app");
  assert.equal("viewerPath" in row,c.expected==="keep",c.id+" emitted metadata");
}
const installedSite = process.argv[2];
if (installedSite) {
  const installed = read(join(installedSite, "🔌️plugin-modules", "📘️stdio-pdf", "🔣️.json"));
  assert.throws(() => projectPdfPlayground(catalog, installed, {...authority, apps: ["s.stdio.pdf@1.6/*#editor"]}, variant));
  assert.throws(() => projectPdfPlayground(catalog, installed, {...authority, variants: ["other"]}, variant));
  const selected = projectPdfPlayground(catalog, installed, authority, variant);
  assert.equal(selected.playgrounds.find(row => row.variant === variant).viewerPath, undefined);
  assert.deepEqual(installed.manifest.apps.map(app => app.id), authority.apps);
  assert.ok(renderPlaygroundSessionTypeScript(variant, selected).includes(JSON.stringify(authority.apps[0])));
  console.log("Projection matched the selected installed descriptor");
}
console.log(fixtures.cases.length + " portable projection cases passed");
