/** ⏳️ Contract: every raw blocking primitive of the process tree is registered with a kind and a declared bound (a new `Atomics.wait` outside the registry fails here), every registered site still exists and still calls it, an expired wait is described in both languages with pid, start, command, age and the next action, and the bound arithmetic is exact.
 * @see ../🧬️schema/🔣️.json */
import {expect,test} from "bun:test";
import {existsSync} from "node:fs";
import {fileURLToPath} from "node:url";
import {WAIT_LOOPS_V1,WAIT_SITES_V1,WaitExpiredErrorV1,describeWaitExpiredV1,findPatternFilesV1,findWaitPrimitiveFilesV1,waitExpiredV1} from "../g1/🟦️.ts";
import schema from "../g3/🔣️.json";

const root=fileURLToPath(new URL("file:///Users/ueli/Documents/semio/"));

test("every file with a raw blocking primitive is a registered wait site",()=>{
 const registered=new Set(WAIT_SITES_V1.map(site=>site.file)),unregistered=findWaitPrimitiveFilesV1(root).filter(file=>!registered.has(file));
 expect(unregistered).toEqual([]);
});

test("every registered site exists, calls the primitive and has a known kind and status",()=>{
 const present=new Set(findWaitPrimitiveFilesV1(root));
 for(const site of WAIT_SITES_V1){
  expect(existsSync(`${root}${site.file}`)).toBe(true);
  expect(present.has(site.file)).toBe(true);
  expect(schema.definitions.Kinds.const).toContain(site.kind);
  expect(["bounded","bounded-unnamed-holder","unreviewed"]).toContain(site.status);
  expect(site.note.en.length).toBeGreaterThan(0);
  expect(site.note.de.length).toBeGreaterThan(0);
 }
 expect(new Set(WAIT_SITES_V1.map(site=>site.id)).size).toBe(WAIT_SITES_V1.length);
});

test("an expired wait names the holder and the next action in both languages",()=>{
 const facts={what:"The compile slot",boundMilliseconds:900000,holder:{pid:4242,start:"2026-11-28T17:23:13Z",command:"rustc --crate-name x",ageSeconds:1234}};
 const en=describeWaitExpiredV1("en",facts),de=describeWaitExpiredV1("de",facts);
 for(const text of [en,de]){for(const part of ["4242","2026-11-28T17:23:13Z","rustc --crate-name x","1234","900"])expect(text).toContain(part);}
 expect(en).toContain("Next:");expect(de).toContain("Nächster Schritt:");
 const error=new WaitExpiredErrorV1(facts);
 expect(error.message).toBe(`${en}\n${de}`);expect(error.facts.holder?.pid).toBe(4242);
});

test("a wait without a known holder still reads as a complete sentence in both languages",()=>{
 const en=describeWaitExpiredV1("en",{what:"The lease",boundMilliseconds:60000}),de=describeWaitExpiredV1("de",{what:"Die Lease",boundMilliseconds:60000});
 expect(en).toContain("unknown");expect(de).toContain("unbekannt");expect(en).not.toContain("{");expect(de).not.toContain("{");
});

test("the bound is exact: a wait expires at its bound and not a millisecond before",()=>{
 expect(waitExpiredV1(1000,1999,1000)).toBe(false);expect(waitExpiredV1(1000,2000,1000)).toBe(true);expect(waitExpiredV1(1000,9000,1000)).toBe(true);
});

test("every file that loops without an end condition or arms a timer is classified, every classified file still does, and every real wait has a bound",()=>{
 const loops=findPatternFilesV1(root,new RegExp(WAIT_LOOPS_V1.patterns.loop,"u")),timers=findPatternFilesV1(root,new RegExp(WAIT_LOOPS_V1.patterns.timer,"u")),registered=new Map(WAIT_LOOPS_V1.entries.map(entry=>[entry.file,entry]));
 expect([...new Set([...loops,...timers])].filter(file=>!registered.has(file)),"unclassified files").toEqual([]);
 for(const entry of WAIT_LOOPS_V1.entries){
  expect(entry.uses.every(use=>(use==="loop"?loops:timers).includes(entry.file)),`${entry.file} still uses ${entry.uses.join(",")}`).toBe(true);
  expect(WAIT_LOOPS_V1.statuses).toContain(entry.status);expect(WAIT_LOOPS_V1.bounds).toContain(entry.bound);
  if(entry.status==="bounded")expect(["deadline","attempts","control","signal"],entry.file).toContain(entry.bound);
  if(entry.status==="not-a-wait")expect(entry.bound,entry.file).toBe("none");
  expect(entry.note.en.length*entry.note.de.length,entry.file).toBeGreaterThan(0);
 }
 expect(new Set(WAIT_LOOPS_V1.entries.map(entry=>entry.file)).size).toBe(WAIT_LOOPS_V1.entries.length);
 expect(WAIT_LOOPS_V1.entries.filter(entry=>entry.status==="unreviewed").length,"the open list only shrinks").toBeLessThanOrEqual(22);
});
