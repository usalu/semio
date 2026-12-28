import { expect, test } from "bun:test";
import Ajv from "ajv";
import fixture from "./🔣️.json";
import { wgpuBrowserMounts } from "../🟦️.ts";
import { createCapturedWgpuConfigurationV1, createPreparedWgpuConfigurationV1 } from "../🎚️config/🟦️.ts";
import { ServeScript } from "../📜️script.ts";

test("held routes use the declared source and captured product roots", () => {
  const schema = { type: "object", required: ["version", "workspace", "moduleRoot", "compilerRoot", "extensionRoot", "fontsRoot", "routes"], properties: { version: { const: 1 }, workspace: { type: "string" }, moduleRoot: { type: "string" }, compilerRoot: { type: "string" }, extensionRoot: { type: "string" }, fontsRoot: { type: "string" }, routes: { type: "object", additionalProperties: { type: "string" } } }, additionalProperties: false };
  expect(new Ajv().validate(schema, fixture)).toBe(true);
  const options = { workspace: fixture.workspace, root: "/overlay/server", profile: "prototype" as const, catalog: { version: 1 as const, targets: [], hosts: [], playgrounds: [] }, moduleRoot: fixture.moduleRoot, compilerRoot: fixture.compilerRoot, extensionRoot: fixture.extensionRoot, capturedFontsRoot: fixture.fontsRoot, bootRoot: "/overlay/boot", libraryRoot: "/overlay/library", workerRoot: "/overlay/worker", pluginStoreWorkerRoot: "/overlay/plugin-store-worker", reloadFile: "/products/cut/activation", assets: [], assetServeMode: "serve" as never };
  const mounts = new Map(wgpuBrowserMounts(options));
  for (const [route, root] of Object.entries(fixture.routes)) expect(mounts.get(route)).toBe(root);
  expect([...mounts.values()]).toContain(fixture.moduleRoot);
  expect([...mounts.values()]).toContain(fixture.extensionRoot);
  expect([...mounts.values()]).toContain(fixture.fontsRoot);
  expect(mounts.get("/👷️plugin-store-worker.js")).toBe("/overlay/plugin-store-worker");
});

test("unissued cuts and mismatched overlay roots are refused", async () => {
  const script = Object.create(ServeScript.prototype) as ServeScript;
  await expect(script.runWithPreparedCutV1([], {} as never, {} as never)).rejects.toThrow();
  expect(() => createPreparedWgpuConfigurationV1({ rootFor: path => path, openFile: () => undefined }, "generation3d", { workspace: "/original", executionRoot: "/wrong", sourceDigest: "a".repeat(64), fontsRoot: "/fonts", rendererRoot: "/renderer" })).toThrow();
});

test("a run source asks for its digest-keyed renderer root and the live root otherwise", () => {
  const asked: string[] = [];
  const capture = { rootFor: (path: string) => { asked.push(path); return path; }, openFile: () => undefined };
  expect(() => createCapturedWgpuConfigurationV1(capture, "generation3d")).toThrow("Missing prepared WGPU artifact");
  const live = asked[0]!;
  asked.length = 0;
  expect(() => createCapturedWgpuConfigurationV1(capture, "generation3d", "/products/renderer/keyed/wasm")).toThrow("Missing prepared WGPU artifact");
  expect(asked[0]).toBe("/products/renderer/keyed/wasm");
  expect(live).not.toBe("/products/renderer/keyed/wasm");
});
