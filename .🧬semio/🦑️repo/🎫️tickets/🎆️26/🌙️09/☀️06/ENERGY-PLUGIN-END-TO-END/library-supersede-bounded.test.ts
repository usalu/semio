import { expect,test } from "bun:test";
import laws from "./library-supersede-wait.json";
import {resolve} from "node:path";
const {librarySupersedeTargetV1,SupersedeGateV1}=await import(resolve(process.env.SUPERSEDE_TEST_SOURCE ?? "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts"));
for(const law of laws.opening) test(law.name,async()=>{
  let waits=0,prompts=0,stores=0;
  let finishWrite!:()=>void;
  const write=new Promise<void>(resolve=>{finishWrite=resolve});
  const controller=new AbortController(), gate=new SupersedeGateV1();
  gate.connect({capture:()=>librarySupersedeTargetV1({
    alive:()=>true, stored:()=>false, store:()=>{stores++;return write;},
    wait:async()=>{if(++waits===law.abortAfterWaits)controller.abort();}, saveFile:async()=>true,
  })});
  gate.subscribe(()=>{const prompt=gate.current();if(prompt!==null){prompts++;queueMicrotask(()=>prompt.answer("cancel"));}});
  const opening=gate.allow(controller.signal);
  let deadline: ReturnType<typeof setTimeout>;
  const observed=await Promise.race([opening,new Promise(resolve=>{deadline=setTimeout(()=>resolve("unsettled"),100)})]);
  clearTimeout(deadline!);
  finishWrite();
  await opening;
  expect(observed).toBe(false);
  expect({waits,prompts,stores}).toEqual({waits:law.waits,prompts:law.prompts,stores:law.stores});
});

test("retry observes the same browser-library write without starting a duplicate", async () => {
  const law = laws.retry;
  let waits = 0, stores = 0;
  let finishWrite!: () => void;
  const write = new Promise<void>(resolve => { finishWrite = resolve; });
  const target = librarySupersedeTargetV1({
    alive: () => true,
    stored: () => waits >= law.confirmedAt,
    store: () => { stores++; return write; },
    wait: async () => { waits++; },
    saveFile: async () => true,
  });
  const first = target.save();
  let deadline: ReturnType<typeof setTimeout>;
  const observed = await Promise.race([first, new Promise(resolve => { deadline = setTimeout(() => resolve("unsettled"), 100); })]);
  clearTimeout(deadline!);
  try {
    expect(observed).toBe("failed");
    expect(waits).toBe(law.firstWaits);
    expect(await target.save()).toBe("saved");
    expect([waits, stores]).toEqual([law.confirmedAt, law.writes]);
  } finally { finishWrite(); await first; }
});
