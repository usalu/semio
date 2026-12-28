import { test, expect } from "bun:test";
import { StrictMode, createElement } from "react";
import { renderHook, waitFor, cleanup, act } from "@testing-library/react";
import { useLaunchLink } from "../🪝️hook/🟦️.ts";
import { writeLaunchLink } from "../🟦️.ts";
import fixture from "../🧫️fixtures/⚖️outcomes.json";

async function hash(payload: string) {
  const result = await writeLaunchLink({origin:"http://localhost",pathname:"/",hash:""}, {payload,mode:fixture.mode});
  if (result.kind !== "link") throw Error("link");
  return new URL(result.url).hash;
}
const program = {controllerId:"forms",actionIds:["openSharedLink"],modeIds:["fill"]};
const applied = {kind:"applied" as const,inputSeq:1};

test("a refused inner form is not called opened and the same link can be retried", async () => {
  window.location.hash = await hash(fixture.invalidPayload);
  const notices: string[] = [], modes: string[] = [], calls: unknown[] = [];
  const host = {ready:true, locale:"en", program, dispatch:async (action: {args:{payload:string}}) => { calls.push(action); return action.args.payload === fixture.invalidPayload ? {kind:"refused" as const,inputSeq:1,reason:"mutation-rejected" as const,retryable:false} : applied; }, changeMode:(mode:string)=>modes.push(mode), notify:(words:string)=>notices.push(words)};
  renderHook(()=>useLaunchLink(host), {wrapper: ({children}) => createElement(StrictMode,null,children)});
  await waitFor(()=>expect(notices.length).toBe(1));
  expect(notices[0]).toBe(fixture.failed.en);
  expect(modes).toEqual([]);
  expect(calls.length).toBe(1);
  const retryHash = window.location.hash;
  const validHash = await hash("valid");
  await act(async()=>{window.dispatchEvent(new Event("hashchange"));});
  expect(calls.length).toBe(1);
  await act(async()=>{window.location.hash=validHash;window.dispatchEvent(new Event("hashchange"));});
  await waitFor(()=>expect(notices.length).toBe(2));
  expect(notices[1]).toContain("Opened");
  expect(modes).toEqual(["fill"]);
  await act(async()=>{window.dispatchEvent(new Event("hashchange"));});
  expect(calls.length).toBe(2);
  await act(async()=>{window.location.hash=retryHash;window.dispatchEvent(new Event("hashchange"));});
  await waitFor(()=>expect(calls.length).toBe(3));
  await waitFor(()=>expect(notices.length).toBe(3));
  expect(notices[2]).toBe(fixture.failed.en);
  cleanup();
});

test("superseded dispatch never reports success", async () => {
  window.location.hash = await hash("superseded");
  const notices: string[] = [], modes: string[] = [];
  const host = {ready:true,locale:"de",program,dispatch:async()=>({kind:"superseded" as const,inputSeq:1,by:2}),changeMode:(mode:string)=>modes.push(mode),notify:(words:string)=>notices.push(words)};
  renderHook(()=>useLaunchLink(host));
  await waitFor(()=>expect(notices.length).toBe(1));
  expect(notices[0]).toBe(fixture.failed.de);
  expect(modes).toEqual([]);
  cleanup();
});

test("in-flight launches serialize and apply the newest hash after the first settles", async () => {
  const first = await hash("first"), second = await hash("second");
  window.location.hash=first;
  const calls: string[] = [], notices: string[] = [];
  let release!: () => void;
  const wait = new Promise<void>(resolve=>{release=resolve});
  const host = {ready:true,locale:"en",program,dispatch:async (action:{args:{payload:string}})=>{calls.push(action.args.payload);if(calls.length===1)await wait;return applied},changeMode:()=>{},notify:(words:string)=>notices.push(words)};
  renderHook(()=>useLaunchLink(host),{wrapper:({children})=>createElement(StrictMode,null,children)});
  await waitFor(()=>expect(calls).toEqual(["first"]));
  await act(async()=>{window.location.hash=second;window.dispatchEvent(new Event("hashchange"));});
  expect(calls).toEqual(["first"]);
  await act(async()=>{release()});
  await waitFor(()=>expect(calls).toEqual(["first","second"]));
  await waitFor(()=>expect(notices.length).toBe(1));
  expect(notices[0]).toContain("Opened");
  cleanup();
});
