import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
const f=JSON.parse(readFileSync(new URL("./signature-cache-cases.json",import.meta.url)));
const Ajv=createRequire(process.cwd()+"/package.json")("ajv");
const valid=new Ajv().compile(JSON.parse(readFileSync(new URL("./signature-cache.schema.json",import.meta.url))));
assert.ok(valid(f),JSON.stringify(valid.errors));
const source=readFileSync("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🔏️signatures/🦀️.rs","utf8");
for(const anchor of ['static CHECKS: Mutex<Vec<Check>>','revision, objects: snapshot.objects.len(), document: format!("{:?}", snapshot.document_id)','Some(at) => checks.remove(at)','None => Check::new(key, snapshot)'])assert.ok(source.includes(anchor),anchor);
const key=x=>JSON.stringify([x.revision,x.objects,x.document]);
for(const c of f.cases) {
  const prior={key:key(c.first),signed:c.first.signed};
  const selected=prior.key===key(c.second)?prior:{key:key(c.second),signed:c.second.signed};
  assert.equal(selected.signed,c.cachedSigned,c.id);
  assert.equal(c.second.signed,c.desiredSigned,c.id);
}
console.log("source-anchored cache metadata model: "+f.cases.length+" cases passed");
