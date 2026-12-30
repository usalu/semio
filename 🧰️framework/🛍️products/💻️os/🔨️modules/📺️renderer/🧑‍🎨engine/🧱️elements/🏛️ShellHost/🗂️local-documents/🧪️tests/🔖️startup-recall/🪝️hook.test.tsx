import {act,renderHook} from "@testing-library/react";
import {expect,it,vi} from "vitest";
import fixture from "./🔣️.json";
import {lastDocumentKeyV1} from "../../🟦️.ts";
import {useStartupRecallV1} from "../../🟦️.tsx";
import {StrictMode} from "react";

it("captures tab identity once and preserves a pending load across catalog refreshes", async () => {
  const key = lastDocumentKeyV1("energy","editor"), device = {get:() => JSON.stringify(fixture.last),set:vi.fn(),remove:vi.fn()};
  sessionStorage.removeItem(key);
  const openFile = vi.fn(async (_document: unknown,_signal: AbortSignal) => {});
  const base = {scope:{ownsPage:true,storage:device},tabOnly:true,owner:{pluginId:"energy",appId:"editor",instanceId:1},ready:false,locked:false,edited:false,openIds:[] as string[],documents:[] as any[],openFile};
  const absent = renderHook(props => useStartupRecallV1(props),{initialProps:base});
  absent.rerender({...base,ready:true,documents:[fixture.document]});
  expect(openFile).not.toHaveBeenCalled(); absent.unmount();
  sessionStorage.setItem(key,JSON.stringify(fixture.last));
  const view = renderHook(props => useStartupRecallV1(props),{initialProps:base});
  sessionStorage.removeItem(key);
  view.rerender({...base,ready:true,documents:[fixture.document]});
  await act(async () => {});
  expect(openFile).toHaveBeenCalledTimes(1);
  const signal = openFile.mock.calls[0]![1];
  view.rerender({...base,ready:true,documents:[{...fixture.document}]});
  expect(signal.aborted).toBe(false); expect(openFile).toHaveBeenCalledTimes(1);
  await act(async () => {view.rerender({...base,ready:true,edited:true,documents:[fixture.document]});});
  expect(signal.aborted).toBe(true); view.unmount();
});

it("starts once in StrictMode and aborts on a real unmount", async () => {
  sessionStorage.setItem(lastDocumentKeyV1("energy","editor"),JSON.stringify(fixture.last));
  const openFile = vi.fn(async (_document: unknown,_signal: AbortSignal) => {});
  const props = {scope:{ownsPage:true,storage:{get:()=>null,set:vi.fn(),remove:vi.fn()}},tabOnly:true,owner:{pluginId:"energy",appId:"editor",instanceId:1},ready:true,locked:false,edited:false,openIds:[] as string[],documents:[fixture.document] as any[],openFile};
  const view = renderHook(() => useStartupRecallV1(props),{wrapper:StrictMode});
  await act(async () => {});
  expect(openFile).toHaveBeenCalledTimes(1);
  const signal = openFile.mock.calls[0]![1];
  expect(signal.aborted).toBe(false);
  view.unmount(); expect(signal.aborted).toBe(true);
});

it.each(["input", "unmount"])("does not start a pending recall after %s", async action => {
  sessionStorage.setItem(lastDocumentKeyV1("energy","editor"),JSON.stringify(fixture.last));
  const openFile = vi.fn(async (_document: unknown,_signal: AbortSignal) => {});
  const props = {scope:{ownsPage:true,storage:{get:()=>null,set:vi.fn(),remove:vi.fn()}},tabOnly:true,owner:{pluginId:"energy",appId:"editor",instanceId:1},ready:false,locked:false,edited:false,openIds:[] as string[],documents:[fixture.document] as any[],openFile};
  const view = renderHook(p => useStartupRecallV1(p),{initialProps:props,wrapper:StrictMode});
  await act(async () => {
    view.rerender({...props,ready:true});
    if (action === "input") window.dispatchEvent(new Event("pointerdown")); else view.unmount();
  });
  expect(openFile).not.toHaveBeenCalled(); view.unmount();
});
