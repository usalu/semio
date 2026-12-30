/** 🧪 Proposed hold contract against the real TypeScript replica; expected to fail until the control is implemented. */
import { afterAll, expect, test } from "bun:test";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, utimesSync, writeFileSync } from "node:fs";
import { dirname, join, parse } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const ticket = dirname(fileURLToPath(import.meta.url));
let root = realpathSync(ticket);
while (!existsSync(join(root, ".git"))) { const parent = dirname(root); if (parent === root || parent === parse(root).root) throw Error("Repository root not found"); root = parent; }
const base = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree");
const replica = await import(pathToFileURL(join(base, "🔁️replica/🟦️.ts")).href);
const journal = await import(pathToFileURL(join(base, "📒️journal/🟦️.ts")).href);
const fixture = JSON.parse(readFileSync(join(ticket, "hold-contract.cases.json"), "utf8"));
const contract = fixture.cases.find((entry: {id: string}) => entry.id === "rebaseline-does-not-release");
const local = contract.actions.find((entry: {op: string}) => entry.op === "put");
const scratch = mkdtempSync(join(ticket, "🗑️generated", "hold-engine-"));
const store = join(scratch, "store"), tree = join(scratch, "tree"), blobs = join(scratch, "blobs");
for (const path of [store, tree, blobs]) mkdirSync(path);
afterAll(() => rmSync(scratch, { recursive: true, force: true }));
const sha = (text: string) => createHash("sha256").update(text).digest("hex");
const clock = Date.now();
const put = async (path: string, value: string, offset: number) => {
  const blob = join(blobs, sha(value));
  writeFileSync(blob, value);
  await journal.writeBlobV1(store, "peer", sha(value), blob);
  await journal.appendEventsV1(store, "peer", [{ version: 1, hlc: journal.formatHlcV1({ ms: clock + offset, counter: 0 }, "peer"), operation: "put", path, sha256: sha(value), bytes: Buffer.byteLength(value), executable: false, base: null }]);
};
const open = () => replica.openReplicaV1({ worktree: tree, storeRoot: store, originId: "held", groupId: "g1", pollMilliseconds: 10, scanSeconds: 900, debounceMilliseconds: 5, persistMilliseconds: 0, now: () => Date.now() + 60_000 });
const events = () => {
  const segments = join(store, "v1", "origins", "held", "segments");
  return existsSync(segments) ? readdirSync(segments).sort().flatMap(name => readFileSync(join(segments, name), "utf8").split("\n").filter(Boolean)) : [];
};

test("a held replica follows a peer without publishing through rebaseline completion and restart", async () => {
  expect(local).toBeDefined();
  await put("baseline.txt", "base\n", -9000);
  let held = await open();
  try {
    await replica.followOnceV1(held);
    expect(readFileSync(join(tree, "baseline.txt"), "utf8")).toBe("base\n");
    const boot = join(tree, ".cache", "f", "boot");
    mkdirSync(boot, { recursive: true });
    const marker = join(boot, "rebaseline.json");
    writeFileSync(marker, JSON.stringify({ version: 1, sequence: 1, by: "heal-g1-server", atMs: Date.now() }));
    writeFileSync(join(tree, ".cache", "f", "publication-hold.json"), JSON.stringify({ version: 1, held: true }));
    writeFileSync(join(tree, local.path), local.value);
    const later = (Date.now() + 2000) / 1000;
    utimesSync(join(tree, local.path), later, later);
    await put("peer.txt", "peer\n", -1000);
    const before = events();
    for (let round = 0; round < 8 && existsSync(marker); round++) { await replica.followOnceV1(held); await replica.publishOnceV1(held); }
    expect(readFileSync(join(tree, "peer.txt"), "utf8")).toBe("peer\n");
    expect(events()).toEqual(before);
    expect(existsSync(marker)).toBe(false);
    await replica.closeReplicaV1(held);
    held = await open();
    await replica.followOnceV1(held);
    await replica.publishOnceV1(held);
    expect(readFileSync(join(tree, local.path), "utf8")).toBe(local.value);
    expect(events()).toEqual(before);
  } finally { await replica.closeReplicaV1(held); }
}, 30000);


test("a test-owned latch holds publication after request removal while peer follow continues", async () => {
  const area=join(scratch,"latch-case"),store=join(area,"store"),tree=join(area,"tree"),blobs=join(area,"blobs");
  for(const path of [area,store,tree,blobs])mkdirSync(path);
  const boot=join(tree,".cache","f");mkdirSync(boot,{recursive:true});
  const request=join(boot,"publication-hold.json"),latch=join(boot,"publication-hold-fence.json");
  writeFileSync(request,JSON.stringify({version:1,held:true}));
  writeFileSync(latch,JSON.stringify({version:1,held:true}));
  rmSync(request);
  const text="peer while held\n",digest=sha(text),blob=join(blobs,digest);writeFileSync(blob,text);
  await journal.writeBlobV1(store,"peer",digest,blob);
  await journal.appendEventsV1(store,"peer",[{version:1,hlc:journal.formatHlcV1({ms:Date.now()-1000,counter:0},"peer"),operation:"put",path:"peer-latch.txt",sha256:digest,bytes:Buffer.byteLength(text),executable:false,base:null}]);
  writeFileSync(join(tree,"local-latch.txt"),"unpublished local\n");
  const openLatch=()=>replica.openReplicaV1({worktree:tree,storeRoot:store,originId:"held",groupId:"g1",pollMilliseconds:10,scanSeconds:900,debounceMilliseconds:5,persistMilliseconds:0,now:()=>Date.now()+60000});
  const own=()=>{const segments=join(store,"v1","origins","held","segments");return existsSync(segments)?readdirSync(segments).sort().flatMap(name=>readFileSync(join(segments,name),"utf8").split("\n").filter(Boolean)):[];};
  let held=await openLatch();
  try{
    const before=own();
    await replica.followOnceV1(held);
    expect(readFileSync(join(tree,"peer-latch.txt"),"utf8")).toBe(text);
    for(const content of [JSON.stringify({version:1,held:true}),JSON.stringify({version:1,held:false}),"malformed"]){
      writeFileSync(latch,content);
      await replica.publishOnceV1(held);
      expect(own()).toEqual(before);
      expect(readFileSync(join(tree,"local-latch.txt"),"utf8")).toBe("unpublished local\n");
    }
    writeFileSync(latch,JSON.stringify({version:1,held:true}));
    await replica.closeReplicaV1(held);held=await openLatch();
    await replica.followOnceV1(held);await replica.publishOnceV1(held);
    expect(existsSync(request)).toBe(false);expect(own()).toEqual(before);
    expect(readFileSync(join(tree,"local-latch.txt"),"utf8")).toBe("unpublished local\n");
  }finally{await replica.closeReplicaV1(held);}
},30000);
