/** 🎯️ A shortcut retains its issuing program and chosen window mount until dispatch. */
import { expect, it, vi } from "vitest";
import { captureShortcutDispatchV1, inputActionWindowV1 } from "../../🟦️.ts";
import { captureWindowMountV1 } from "../../../⌨️window-scope/mount.ts";
import fixture from "./🔣️.json";
it("captures the exact focused mount and program before deferred dispatch", () => {
  const first = Symbol("first"), next = Symbol("replacement"), mounts = new Map([[fixture.focused,first]]), send = vi.fn();
  const submit = captureShortcutDispatchV1(send, fixture.program, fixture.focused, mounts);
  mounts.set(fixture.focused,next);
  submit({ controllerId:"raster",action:fixture.action });
  const action = send.mock.calls[0]![0];
  expect(action.targetProgram).toEqual(fixture.program);
  expect(action.shortcutWindow).toEqual({id:fixture.focused,mount:first});
  expect(inputActionWindowV1(action,fixture.other)).toBe(fixture.focused);
  expect(captureWindowMountV1(() => mounts,fixture.focused,action.shortcutWindow.mount)()).toBe(false);
});
it("captures an explicitly targeted window and preserves domain arguments", () => {
  const first = Symbol("first"), other = Symbol("other"), mounts = new Map([[fixture.focused,first],[fixture.other,other]]), send = vi.fn();
  const submit = captureShortcutDispatchV1(send, fixture.program, fixture.focused, mounts);
  submit({controllerId:"raster",action:fixture.action,args:{windowId:fixture.other,value:3}});
  const action = send.mock.calls[0]![0];
  expect(action.shortcutWindow).toEqual({id:fixture.other,mount:other});
  expect(action.args).toEqual({windowId:fixture.other,value:3});
});
it("preserves a windowless issuance instead of using later focus", () => {
  const send = vi.fn();
  const submit = captureShortcutDispatchV1(send, fixture.program, null, new Map());
  submit({controllerId:"raster",action:fixture.action});
  expect(inputActionWindowV1(send.mock.calls[0]![0],fixture.focused)).toBeNull();
});

it("does not adopt a window first mounted after issuance", () => {
  const mounts = new Map<string,symbol>(), send = vi.fn();
  const submit = captureShortcutDispatchV1(send, fixture.program, fixture.focused, mounts);
  mounts.set(fixture.focused,Symbol("later"));
  submit({controllerId:"raster",action:fixture.action});
  const action = send.mock.calls[0]![0];
  expect(action.shortcutWindow).toEqual({id:fixture.focused,mount:null});
  expect(captureWindowMountV1(() => mounts,fixture.focused,action.shortcutWindow.mount)()).toBe(false);
});
it("preserves a window explicitly carried by provenance", () => {
  const token = Symbol("owned"), mounts = new Map([[fixture.other,token]]), send = vi.fn();
  const submit = captureShortcutDispatchV1(send, fixture.program, fixture.focused, mounts);
  submit({controllerId:"raster",action:fixture.action,args:{windowId:fixture.focused},provenance:{windowId:fixture.other,origin:"user",causedBy:null}});
  expect(send.mock.calls[0]![0].shortcutWindow).toEqual({id:fixture.other,mount:token});
});
