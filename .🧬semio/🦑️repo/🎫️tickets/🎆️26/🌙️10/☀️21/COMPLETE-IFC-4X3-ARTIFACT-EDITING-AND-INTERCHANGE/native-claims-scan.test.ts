import { expect, test } from "bun:test";

type Row = { name: string; value: string | null };
const stamp = (name: string) => Number(/^(\d{13})-/.exec(name)?.[1] ?? Infinity);
const eligible = (r: Row, since: number) => r.name.endsWith(".json") && !r.name.startsWith(".") && stamp(r.name) >= since;
function reference(dirs: Row[][], since: number, cap: number) {
  const events: string[] = []; let damaged = 0;
  for (const dir of dirs) for (const row of dir.filter(r => eligible(r, since)).sort((a,b) => a.name < b.name ? 1 : a.name > b.name ? -1 : 0)) {
    if (events.length >= cap) return { events, damaged };
    if (row.value === null) damaged++; else events.push(row.value);
  }
  return { events, damaged };
}
async function scan(dirs: Row[][], since: number, cap: number, memo: Map<Row, string | null>, signal?: AbortSignal) {
  const events: string[] = []; let damaged = 0, reads = 0;
  for (const dir of dirs) {
    signal?.throwIfAborted();
    const rows = dir.filter(r => eligible(r, since)).sort((a,b) => a.name < b.name ? 1 : a.name > b.name ? -1 : 0);
    for (let i = 0; i < rows.length; i += 2) {
      signal?.throwIfAborted();
      const batch = await Promise.all(rows.slice(i,i+2).map(async row => {
        if (!memo.has(row)) { reads++; memo.set(row,row.value); }
        return memo.get(row)!;
      }));
      for (const value of batch) {
        if (events.length >= cap) return { events, damaged, reads };
        if (value === null) damaged++; else events.push(value);
      }
    }
  }
  return { events, damaged, reads };
}
test("ordered capped scans preserve the separate retention selection and reuse reads", async () => {
  const dirs: Row[][] = [[{name:"1000000000000-a.json",value:"old"},{name:"broken.json",value:null},{name:".hidden.json",value:"hidden"}], [{name:"1999999999999-b.json",value:"fresh-b"},{name:"1999999999998-c.json",value:"fresh-c"}]];
  const memo = new Map<Row,string|null>();
  const full = await scan(dirs, 0, 2, memo);
  const recent = await scan(dirs, 1500000000000, 2, memo);
  expect({events:full.events,damaged:full.damaged}).toEqual(reference(dirs,0,2));
  expect({events:recent.events,damaged:recent.damaged}).toEqual(reference(dirs,1500000000000,2));
  expect(full.events).toEqual(["old","fresh-b"]);
  expect(recent.events).toEqual(["fresh-b","fresh-c"]);
  expect(recent.reads).toBe(0);
});
test("cancellation stops before any file is read", async () => {
  const c = new AbortController(); c.abort(); const memo = new Map<Row,string|null>();
  await expect(scan([[{name:"x.json",value:"x"}]],0,2,memo,c.signal)).rejects.toBeDefined();
  expect(memo.size).toBe(0);
});

test("owner folding retains overlapping claims and releases", async () => {
  const { foldClaimEventsV1, checkClaimV1 } = await import(process.cwd() + "/🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🟦️.ts");
  const now = Date.now();
  const events = [
    {version:1 as const,id:"a",kind:"claimed" as const,agent:"alice",path:"src/",atMs:now-3},
    {version:1 as const,id:"b",kind:"claimed" as const,agent:"bob",path:"src/item",atMs:now-2}
  ];
  const state = foldClaimEventsV1(events,now);
  expect(checkClaimV1(state,"bob","src/item").holder).toBe("alice");
  const released = foldClaimEventsV1([...events,{version:1 as const,id:"c",kind:"released" as const,agent:"alice",path:"src/",atMs:now-1}],now);
  expect(checkClaimV1(released,"bob","src/item").granted).toBe(true);
});

test("existing async reader matches synchronous reader on ephemeral owner files", async () => {
  const { mkdtemp, rm, writeFile } = await import("node:fs/promises");
  const { join } = await import("node:path");
  const owner = await import(process.cwd() + "/🧰️framework/🔨️modules/📁️filesystem/🏷️file-claims/🟦️.ts");
  const dir = await mkdtemp(process.cwd() + "/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️10/☀️21/COMPLETE-IFC-4X3-ARTIFACT-EDITING-AND-INTERCHANGE/🗑️generated/claim-");
  try {
    const now = Date.now();
    const a = {version:1,id:"00000001",kind:"claimed",agent:"alice",path:"src/",atMs:now-1};
    const b = {version:1,id:"00000002",kind:"released",agent:"alice",path:"src/",atMs:now};
    await writeFile(join(dir, String(now-1)+"-alice-00000001.json"),JSON.stringify(a));
    await writeFile(join(dir, String(now)+"-alice-00000002.json"),JSON.stringify(b));
    await writeFile(join(dir,"broken.json"),"{");
    await writeFile(join(dir,".ignored.json"),"{");
    const sync = owner.readClaimEventsV1([dir]);
    const asyncResult = await owner.readClaimEventsAsyncV1([dir]);
    expect(asyncResult).toEqual(sync);
    expect(sync.events).toHaveLength(2);
    expect(sync.damaged).toBe(1);
    expect(owner.foldClaimEventsV1(asyncResult.events,now)).toEqual(owner.foldClaimEventsV1(sync.events,now));
  } finally { await rm(dir,{recursive:true,force:true}); }
});
