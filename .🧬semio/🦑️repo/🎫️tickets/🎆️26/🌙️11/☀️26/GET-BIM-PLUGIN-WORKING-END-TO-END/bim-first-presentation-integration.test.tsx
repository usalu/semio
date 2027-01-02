import { expect,test } from "bun:test";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { JSDOM } from "jsdom";
import React,{ act,useLayoutEffect } from "react";
import { createRoot } from "react-dom/client";
import { BrowserPaintReceipts } from "./bim-browser-paint-receipts";
import { BrowserFirstPaint } from "./bim-first-presentation-challenge";

type Row = {path:string;after:string};
const sha = (bytes: Uint8Array) => Bun.SHA256.hash(bytes,"hex");
const stage = new URL("./🗑️generated/bim-first-presentation-integration-stage/",import.meta.url);
const wire = new URL("./🗑️generated/bim-first-paint-challenge-stage/",import.meta.url);
const read = (dir: URL,suffix:string) => {
  const { changes } = JSON.parse(readFileSync(new URL("review.json",dir),"utf8")) as {changes:Row[]};
  const row = changes.find(row => row.path.endsWith(suffix))!;
  const data = readFileSync(new URL(row.after,dir));
  expect(sha(data)).toBe(row.after);
  return data.toString();
};
const compile = async (text:string) => import("data:text/javascript;base64," +
  Buffer.from(new Bun.Transpiler({loader:"ts"}).transformSync(text)).toString("base64"));
const owner = {
  scope:{spaceId:"site",documentId:"bim"},clientInstanceId:"client",
  verifiedSurfaceId:"surface",activationGeneration:"4",instanceId:0,
};
const mount = {session:"actor",type:"mount",sequence:1,windowId:"plan",kind:"plan",incarnation:"first"} as const;
const patch = {...owner,surface:"plan",revision:7,receipt:[1,0,1,1]};

test("the staged routes keep capability disabled and require post-layout, exact patch acknowledgements", () => {
  expect(sha(readFileSync(new URL("review.json",stage)))).toBe("110a85efec02b25d4fc620d6aedf85b98381a1eaff054053bf4626d80f02c713");
  expect(read(stage,"mount-authority-policy.ts")).toContain("MOUNT_AUTHORITY_ENABLED = false");
  const worker = read(stage,"🏪️store/👷️worker/🟦️.ts");
  expect(worker.indexOf('kind: "browser-actor-mount-transition-ack"')).toBeLessThan(worker.indexOf("reservation.offerFirstPaint(request.transition)"));
  expect(worker).toContain('case "browser-actor-mount-paint-challenge-ack"');
  const capture = read(stage,"🗃️state/🟦️.ts");
  expect(capture).toContain("this.currentMountPatch(binding)");
  expect(capture).toContain("binding.revision === this.renderedSurfaceRevisions.get(binding.surface)");
  expect(capture).toContain("this.mountPaintChallenges?.retire(closing)");
  const dispatcher = read(stage,"🎯️action-dispatch/🟦️.ts");
  expect(dispatcher).toContain("const painted = tracked ? this.session.mountActionCurrent(request) :");
  expect(dispatcher).toContain("this.session.admitsPaintedSecondaryWindow(");
  expect(read(stage,"🧵️backbone-worker/🟦️.ts")).toContain("postFirstPaintAck");
});

test("an unchanged patch authorizes a new ID incarnation only after its React commit and exact Worker confirmation", async () => {
  const candidate = JSON.parse(readFileSync(new URL("./🗑️generated/bim-candidate-source-1625.json",import.meta.url),"utf8"));
  const patchAdapter = pathToFileURL(candidate.root+"/🧰️framework/🔨️modules/🌐️browser-bundle/🩹️patch-handoff/🟦️.ts").href;
  const codec = await compile(read(wire,"🧱️worker-wire/🪟️mount/🟦️.ts")
    .replace("../../../🌐️browser-bundle/🩹️patch-handoff/🟦️.ts",patchAdapter));
  const receiver = new codec.MountReceiver("actor",async () => {});
  const worker = new codec.MountPaintChallenges(receiver,(binding: typeof patch) => binding.revision === patch.revision);
  const bank = new BrowserPaintReceipts(), presentation = new BrowserFirstPaint(bank);
  bank.appliedPatch(patch);
  await receiver.receive(mount);
  bank.confirm({...patch,kind:"browser-actor-mount-paint",mount});
  await receiver.receive({...mount,type:"close",sequence:2});
  const next = {...mount,sequence:3,incarnation:"new"};
  await receiver.receive(next);
  const offer = worker.issue({...patch,mount:next});
  expect(presentation.offer(offer)).toBe(true);

  const source = read(stage,"🗣️Interpreter/🟦️.tsx");
  const effect = source.match(/  useLayoutEffect\(\(\) => \{\n    if \(root !== null\) confirmFirstPaint\?\.\(\);\n  \}, \[root, confirmFirstPaint\]\);/u)?.[0];
  expect(effect).toBeDefined();
  const exact = await compile("export default (useLayoutEffect,root,confirmFirstPaint) => {\n"+effect+"\n};");
  const dom = new JSDOM("<main id='app'></main>");
  const names = ["window","document","navigator","IS_REACT_ACT_ENVIRONMENT"];
  const originals = names.map(name => Object.getOwnPropertyDescriptor(globalThis,name));
  names.forEach(name => Object.defineProperty(globalThis,name,{value:name==="IS_REACT_ACT_ENVIRONMENT"?true:Reflect.get(dom.window,name),configurable:true}));
  const root = createRoot(document.getElementById("app")!);
  const acks: unknown[] = [];
  const confirmFirstPaint = presentation.capture(owner,next,7,() => true,ack => {
    acks.push(ack);
    const confirmed = worker.acknowledge(ack);
    return !!confirmed && presentation.confirm(confirmed);
  });
  const Probe = ({ready}: {ready:boolean}) => {
    exact.default(useLayoutEffect,ready ? "rendered-pane" : null,confirmFirstPaint);
    return ready ? <div data-pane="plan"/> : null;
  };
  try {
    await act(async () => root.render(<React.StrictMode><Probe ready={false}/></React.StrictMode>));
    expect(acks).toEqual([]);
    expect(receiver.admits(next,7)).toBe(false);
    expect(bank.get(owner,next,7)).toBeNull();
    await act(async () => root.render(<React.StrictMode><Probe ready/></React.StrictMode>));
    expect(acks).toHaveLength(1);
    expect(receiver.admits(next,7)).toBe(true);
    expect(bank.get(owner,next,7)?.receipt).toEqual(patch.receipt);
    expect(bank.get(owner,mount,7)).toBeNull();
  } finally {
    await act(async () => root.unmount());
    names.forEach((name,index) => { const prior=originals[index]; if (prior) Object.defineProperty(globalThis,name,prior); else Reflect.deleteProperty(globalThis,name); });
    dom.window.close();
  }
});
