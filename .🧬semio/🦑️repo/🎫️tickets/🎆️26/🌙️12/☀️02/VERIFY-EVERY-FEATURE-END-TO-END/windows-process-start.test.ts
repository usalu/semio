import {test, expect, mock} from "bun:test";
import * as child from "node:child_process";
import {fileURLToPath} from "node:url";

const root = fileURLToPath(new URL("../../../../../../../🧰️framework/🔨️modules/🏃️process",import.meta.url)).replaceAll("\\", "/");
let nativeCalls = 0, shellCalls = 0, nativeValue: number | undefined = 1735689600123, shellValue = "1735689600999", shellStatus = 0;
mock.module(root + "/🪪️agent-sessions/🧭️ancestry/🪟️native/🟦️.ts", () => ({readWindowsProcessStartNativeV1: () => { nativeCalls++; return nativeValue; }}));
mock.module("node:child_process", () => ({...child, spawnSync: () => { shellCalls++; return {status: shellStatus, stdout: shellValue}; }}));
const identity = await import(root + "/🔖️identity/🟦️.ts");

test("Windows process start dispatch prefers kernel creation time", () => {
  expect(identity.readProcessStartV1(1234, "win32")).toBe(1735689600123);
  expect(nativeCalls).toBe(1);
  expect(shellCalls).toBe(0);
});

test("inconclusive kernel reads retain CIM outcomes", () => {
  nativeValue = undefined;
  shellValue = "1735689600999";
  expect(identity.readProcessStartV1(1234, "win32")).toBe(1735689600999);
  shellValue = "gone";
  expect(identity.readProcessStartV1(1234, "win32")).toBe("gone");
  shellStatus = 1;
  expect(identity.readProcessStartV1(1234, "win32")).toBe("unknown");
  expect(shellCalls).toBe(3);
  expect(identity.processIdentityVerdictV1({pid:1234,startMs:1735689600123},1735693200123)).toBe("reused");
});
