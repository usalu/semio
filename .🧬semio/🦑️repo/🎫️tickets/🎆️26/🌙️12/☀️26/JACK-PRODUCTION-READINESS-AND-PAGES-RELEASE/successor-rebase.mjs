import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { lstat, mkdir, readFile, readdir, writeFile } from "node:fs/promises";
import { dirname, join, relative } from "node:path";
import { fileURLToPath } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
const root = process.cwd(), generated = join(ticket, "🗑️generated");
const digest = value => createHash("sha256").update(value).digest("hex");
const same = (a, b) => a !== null && b !== null && a.equals(b);
const pathCheck = path => {
  assert(typeof path === "string" && path.length > 0 && !path.includes("\\") && !path.startsWith("/") && path.split("/").every(x => x && x !== "." && x !== ".."), path);
};
const lengthCheck = path => assert(path.length <= 256, "path exceeds 256 characters: " + path);
const sorted = items => [...items].sort();
function validateStage(stage) {
  const { meta, writes, bases } = stage;
  assert.equal(meta.version, 1);
  assert(Array.isArray(meta.deletes));
  assert.equal(new Set(meta.deletes).size, meta.deletes.length);
  for (const p of [...Object.keys(meta.bases), ...meta.deletes, ...writes.keys()]) pathCheck(p);
  for (const p of meta.deletes) assert(!writes.has(p) && Object.hasOwn(meta.bases, p), "invalid deletion: " + p);
  for (const [p, hash] of Object.entries(meta.bases)) {
    assert.match(hash, /^[0-9a-f]{64}$/);
    assert(writes.has(p) || meta.deletes.includes(p), "orphan base: " + p);
    const bytes = bases.get(hash);
    assert(bytes && digest(bytes) === hash, "corrupt base: " + p);
  }
}
function plan(predecessor, successor, live, overlap, simulate) {
  validateStage(predecessor); validateStage(successor);
  assert.deepEqual(predecessor.meta.deletes, []);
  assert(predecessor.writes.has(overlap) && successor.writes.has(overlap), "missing authorized overlap");
  assert(!same(predecessor.writes.get(overlap), successor.writes.get(overlap)), "overlap contains no successor change");
  const writes = new Map(), bases = new Map(), rebasedBases = {}, dropped = [];
  for (const [p, candidate] of predecessor.writes) {
    assert(successor.writes.has(p), "predecessor write missing from successor: " + p);
    assert.equal(successor.meta.bases[p], predecessor.meta.bases[p], "predecessor base differs: " + p);
    if (p !== overlap) assert(same(candidate, successor.writes.get(p)), "unauthorized overlap edit: " + p);
    const current = live.get(p) ?? null;
    if (simulate) {
      const expected = predecessor.meta.bases[p] ? predecessor.bases.get(predecessor.meta.bases[p]) : null;
      assert(same(current, candidate) || (current === null && expected === null) || same(current, expected), "predecessor source changed: " + p);
    } else assert(same(current, candidate), "predecessor is not landed exactly: " + p);
    if (p !== overlap) dropped.push(p);
  }
  for (const [p, candidate] of successor.writes) {
    if (predecessor.writes.has(p) && p !== overlap) continue;
    if (p === overlap) {
      const old = predecessor.writes.get(p), h = digest(old);
      rebasedBases[p] = h; bases.set(h, old); writes.set(p, candidate);
      continue;
    }
    const current = live.get(p) ?? null, original = successor.meta.bases[p];
    if (original) {
      assert(current !== null && digest(current) === original, "successor base changed: " + p);
      rebasedBases[p] = original; bases.set(original, successor.bases.get(original));
    } else assert.equal(current, null, "new successor path already exists: " + p);
    writes.set(p, candidate);
  }
  for (const p of successor.meta.deletes) {
    const hash = successor.meta.bases[p], current = live.get(p) ?? null;
    assert(current !== null && digest(current) === hash, "deletion base changed: " + p);
    rebasedBases[p] = hash; bases.set(hash, successor.bases.get(hash));
  }
  return { meta: { ...successor.meta, bases: rebasedBases, deletes: [...successor.meta.deletes] }, writes, bases, dropped: sorted(dropped) };
}
async function walk(dir, prefix = "") {
  const result = [];
  for (const e of await readdir(join(dir, prefix), { withFileTypes: true })) {
    const path = prefix ? prefix + "/" + e.name : e.name;
    pathCheck(path); lengthCheck(join(dir, path));
    if (e.isDirectory()) result.push(...await walk(dir, path));
    else { assert(e.isFile(), "nonregular stage entry: " + path); result.push(path); }
  }
  return sorted(result);
}
/** 🗃️ Finds an unchanged content-addressed base from the stages used to compose a successor. */
async function composedBase(hash, sources) {
  for (const source of sources) {
    try {
      const bytes = await readFile(join(generated, source, "base", hash));
      assert.equal(digest(bytes), hash, "corrupt composed stage base: " + hash);
      return bytes;
    } catch (error) {
      if (error.code !== "ENOENT") throw error;
    }
  }
  throw Error("missing composed stage base: " + hash);
}
async function readStage(name, pins, sources = []) {
  const dir = join(generated, name), files = await walk(dir);
  assert.deepEqual(files, sorted(Object.keys(pins)), name + " inventory changed");
  const all = new Map();
  for (const p of files) {
    const bytes = await readFile(join(dir, p));
    assert.equal(digest(bytes), pins[p], name + " changed: " + p);
    all.set(p, bytes);
  }
  const meta = JSON.parse(all.get("stage.json").toString("utf8"));
  assert.equal(meta.id, name);
  const bases = new Map([...all].filter(([p]) => p.startsWith("base/")).map(([p,b]) => [p.slice(5),b]));
  for (const hash of new Set(Object.values(meta.bases))) {
    assert.match(hash, /^[0-9a-f]{64}$/);
    if (!bases.has(hash)) bases.set(hash, await composedBase(hash, sources));
  }
  return {
    meta,
    writes: new Map([...all].filter(([p]) => p.startsWith("tree/")).map(([p,b]) => [p.slice(5),b])),
    bases,
  };
}
async function current(paths) {
  const result = new Map();
  for (const p of paths) {
    pathCheck(p); const file = join(root, p); lengthCheck(file);
    try {
      const info = await lstat(file);
      assert(info.isFile() && !info.isSymbolicLink(), "nonregular live path: " + p);
      result.set(p, await readFile(file));
    } catch (e) { if (e.code !== "ENOENT") throw e; result.set(p, null); }
  }
  return result;
}
function stage(meta, writes, old) {
  const bases = new Map(Object.entries(old).map(([p,b]) => [digest(Buffer.from(b)),Buffer.from(b)]));
  return { meta:{ version:1, id:meta, lane:"test", title:"fixture", bases:Object.fromEntries(Object.entries(old).map(([p,b])=>[p,digest(Buffer.from(b))])), deletes:["removed"] },
    writes:new Map(Object.entries(writes).map(([p,b])=>[p,Buffer.from(b)])), bases };
}
function selfTest() {
  const before = { common:"old-common", overlap:"old-overlap" };
  const predecessor = stage("p",{common:"new-common",overlap:"new-overlap"},before);
  predecessor.meta.deletes = [];
  const successor = stage("s",{common:"new-common",overlap:"successor-overlap",extra:"new-extra",added:"new-added"},{...before,extra:"old-extra",removed:"old-removed"});
  const live = new Map(Object.entries({common:"new-common",overlap:"new-overlap",extra:"old-extra",removed:"old-removed"}).map(([p,b])=>[p,Buffer.from(b)])); live.set("added",null);
  const x = plan(predecessor,successor,live,"overlap",false);
  assert.deepEqual(x.dropped,["common"]); assert.deepEqual(x.meta.deletes,["removed"]);
  assert.equal(x.meta.bases.removed,digest(Buffer.from("old-removed")));
  assert.equal(x.bases.get(x.meta.bases.removed).toString(),"old-removed");
  assert.equal(x.meta.bases.overlap,digest(Buffer.from("new-overlap")));
  assert.equal(x.writes.get("overlap").toString(),"successor-overlap");
  assert(!x.writes.has("common") && !Object.hasOwn(x.meta.bases,"common"));
  for (const [path,value] of [["common","wrong"],["overlap","wrong"],["extra","wrong"],["removed","wrong"],["added","unexpected"]]) {
    const changed = new Map(live); changed.set(path,Buffer.from(value)); assert.throws(()=>plan(predecessor,successor,changed,"overlap",false),undefined,path);
  }
  const changedSuccessor = { ...successor, writes:new Map(successor.writes) }; changedSuccessor.writes.set("common",Buffer.from("other"));
  assert.throws(()=>plan(predecessor,changedSuccessor,live,"overlap",false));
  const beforeLive=new Map(live);beforeLive.set("common",Buffer.from("old-common"));beforeLive.set("overlap",Buffer.from("old-overlap"));
  assert.throws(()=>plan(predecessor,successor,beforeLive,"overlap",false));
  assert.deepEqual(plan(predecessor,successor,beforeLive,"overlap",true).dropped,["common"]);
  const badBase = { ...successor, bases:new Map(successor.bases) }; badBase.bases.set(successor.meta.bases.removed,Buffer.from("corrupt"));
  assert.throws(()=>plan(predecessor,badBase,live,"overlap",false));
  const badDeletion = { ...successor, meta:{...successor.meta,deletes:["removed","removed"]} };
  assert.throws(()=>plan(predecessor,badDeletion,live,"overlap",false));
  assert.throws(()=>pathCheck("../escape"));
  assert.throws(()=>lengthCheck("x".repeat(257))); lengthCheck("x".repeat(256));
  console.log(JSON.stringify({selfTest:"passed", checks:"deletions, original bytes, exact overlap, all drift classes, simulated landing, path limit"}));
}
const args = process.argv.slice(2);
if (args.length === 1 && args[0] === "--self-test") { selfTest(); process.exit(0); }
const [action, second, third] = args;
assert(action === "--plan" && args.length <= 2 || action === "--write" && (args.length === 2 || args.length === 3),
  "use --self-test, --plan [jo|ju|jx|kx] or --write <new-stage> [jo|ju|jx|kx]");
const successor = (action === "--plan" ? second : third) ?? "jo";
assert(["jo", "ju", "jx", "kx"].includes(successor), "unknown successor");
const pins = JSON.parse(await readFile(join(ticket,"successor-rebase-pins.json"),"utf8"));
assert.equal(pins.version,1);
const inputs = () => Promise.all([
  readStage("jn", pins.stages.jn),
  readStage(successor, pins.stages[successor], successor === "jo" ? [] : ["jo", "bt", "js", "jt", "jw", "ka"]),
]);
const [pred, succ] = await inputs();
const overlap = "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/🔌️jack/🔨️modules/🧠️lsp/📦️packages/🦀️rust/📜️script.ts";
const paths = new Set([...pred.writes.keys(),...succ.writes.keys(),...succ.meta.deletes]);
const live = await current(paths), result = plan(pred,succ,live,overlap,action==="--plan");
const name = action === "--write" ? second : { jo: "jp", ju: "jv", jx: "jy", kx: "jz" }[successor];
assert.match(name,/^j[a-z]$/); assert(!["jn","jo","ju","jx"].includes(name));
const out = join(generated,name);
const targets = [out,join(out,"stage.json"),...result.bases.keys()].map((p,i)=> i<2?p:join(out,"base",p));
for (const p of result.writes.keys()) targets.push(join(out,"tree",p));
for (const p of targets) lengthCheck(p);
if(action==="--write") {
  await mkdir(out);
  await mkdir(join(out,"base"));
  for(const [h,b] of result.bases) await writeFile(join(out,"base",h),b,{flag:"wx"});
  for(const [p,b] of result.writes){const dest=join(out,"tree",p);await mkdir(dirname(dest),{recursive:true});await writeFile(dest,b,{flag:"wx"});}
  for(const [h,bytes] of result.bases) assert(same(await readFile(join(out,"base",h)),bytes), "written base differs: "+h);
  for(const [path,bytes] of result.writes) assert(same(await readFile(join(out,"tree",path)),bytes), "written candidate differs: "+path);
  const [predAgain,succAgain] = await inputs();
  plan(predAgain,succAgain,await current(paths),overlap,false);
  await writeFile(join(out,"stage.json"),JSON.stringify({...result.meta,id:name},null,2)+"\n",{flag:"wx"});
}
console.log(JSON.stringify({mode:args[0],destination:out,dropped:result.dropped.length,writes:result.writes.size,deletes:result.meta.deletes.length,maxPathUnits:Math.max(...targets.map(p=>p.length)),overlapBase:result.meta.bases[overlap]}));
