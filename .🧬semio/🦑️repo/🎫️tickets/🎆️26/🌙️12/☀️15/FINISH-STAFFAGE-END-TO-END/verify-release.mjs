import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync,readdirSync} from "node:fs";
import {inflateSync} from "node:zlib";
import {join} from "node:path";
const root = "🎓️teaching/🏛️architecture/🧍️staffage";
const release = process.argv[2] ?? join(root,"🌐️site/📦️packages/🟦️typescript/dist/release");
const catalog = join(root,"🗂️catalog");
const read = file=>readFileSync(file,"utf8");
const manifest = JSON.parse(read(join(catalog,"🔣️.json")));
assert.equal(manifest.entries.length,390);
assert.equal(readdirSync(release).includes(".staffage-unfinished"),false);
const urls = new Set();
const folders = new Map(manifest.categories.map(c=>[c.id,c.folder]));
const entries = new Map(manifest.entries.map(e=>[e.id,join(catalog,folders.get(e.category),e.id)]));
const pending = new Set(manifest.entries.flatMap(e=>e.styles.map(s=>e.id+"/"+s)));
const stale = [];
const unpack = value=>JSON.parse(inflateSync(Buffer.from(value,"base64")).toString());
for(const name of readdirSync(join(release,"assets"))){
  assert.ok(!name.endsWith(".staffage-swap"));
  if(name.endsWith(".css")) {
    for(const [,url] of read(join(release,"assets",name)).matchAll(/url\(["']?(\/[^"')]+)["']?\)/g)) {
      const file = decodeURIComponent(url);
      assert.ok(readFileSync(join(release,file)).length,file);
      urls.add(file);
    }
  }
  if(!name.endsWith(".js"))continue;
  const code = read(join(release,"assets",name));
  assert.ok(!code.includes("STAFFAGE_DEFERRED:"),name);
  if(!name.startsWith("🔣"))continue;
  const payload = code.slice(code.indexOf(" = ")+3,code.lastIndexOf(";\n\nexport"));
  if(payload.startsWith("JSON.parse(")){
    const json = JSON.parse(payload.slice(11,-1));
    const {rendition:{asset,style}} = JSON.parse(json);
    const id = asset+"/"+style;
    assert.ok(pending.delete(id),id);
    const source = read(join(entries.get(asset),"🎭️styles",style,"🔣️.json"));
    if(json!==JSON.stringify(JSON.parse(source)))stale.push(id);
  } else if(payload.startsWith('{"drawings":')){
    const data = JSON.parse(payload);
    const header = unpack(data.header);
    const id = header.id+"/realistic";
    assert.ok(pending.delete(id),id);
    const source = read(join(entries.get(header.id),"🔣️.json"));
    if(data.revision!=="sha256:"+createHash("sha256").update(source.replaceAll("\r\n","\n")).digest("hex"))stale.push(id);
    assert.deepEqual(data.issues,[]);
    for(const scale of ["50","100","200","500"]){
      if(!data.drawings[scale]){stale.push(id+"/"+scale);continue;}
      const geometry = unpack(data.drawings[scale]);
      for(const view of ["elevation","front","plan"])assert.ok(geometry[view].length,id);
      assert.ok(unpack(data.scales[scale]).body.length,id);
    }
  }
}
console.log({cssAssets:urls.size,pending:pending.size,stale:stale.length,examples:stale.slice(0,8)});
assert.equal(pending.size+stale.length,0);

