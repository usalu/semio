import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { parse } from "smol-toml";
import * as playground from "../../🟦️.ts";

test("prepared WGPU selects its actual authored Cargo package", () => {
  const selection = playground.preparedWgpuCargoSelectionV1();
  const text = readFileSync(resolve(selection.manifest), "utf8");
  const authored = Bun.TOML.parse(text) as { package: { name: string } };
  expect(parse(text)).toEqual(authored);
  expect(selection.packages).toEqual([authored.package.name]);
  expect(authored.package.name).toBe("semio-renderer-wgpu-component");
});

test("prepared WGPU exposes separate input, renderer and received-server phases", () => {
  expect(typeof playground.ensureWgpuBrowserInputsV1).toBe("function");
  expect(typeof playground.ensurePreparedWgpuRendererV1).toBe("function");
  expect(typeof playground.serveReceivedWgpuPlaygroundV1).toBe("function");
});

test("renderer and server reject copied cut data before launching work", async () => {
  const cut = { version: 1 as const, sourceRoot: resolve("fixture-cut"), sourceDigest: "a".repeat(64) };
  const invocation = {} as never, control = { signal: new AbortController().signal } as never;
  await expect(playground.ensurePreparedWgpuRendererV1(process.cwd(), invocation, "prototype", cut, control)).rejects.toThrow("actual-held-playground-source-cut-required");
  await expect(playground.serveReceivedWgpuPlaygroundV1(process.cwd(), invocation, "generation3d", "prototype", cut, control)).rejects.toThrow("actual-received-playground-source-cut-required");
});
