import { describe, expect, test } from "bun:test";
import { EventEmitter } from "node:events";
import { existsSync } from "node:fs";
import type { BrowserType } from "playwright";
import { launchPackedBrowserV1 } from "./wfc-packed-launch.ts";

describe("packed browser launch", () => {
  test("isolates Darwin Firefox per launch and removes data on disconnect", async () => {
    const child = new EventEmitter();
    let env: Record<string, string> | undefined;
    const engine = { executablePath: () => "/firefox", launch: async (options: { env?: Record<string, string> }) => { env = options.env; return child; } } as unknown as BrowserType;
    const original = process.env.MOZ_APP_DATA;
    await launchPackedBrowserV1(engine, "firefox", "darwin");
    expect(env?.MOZ_APP_DATA).toBeDefined();
    expect(env?.MOZ_LOCAL_APP_DATA).toBeDefined();
    expect(env?.MOZ_APP_DATA).not.toBe(env?.MOZ_LOCAL_APP_DATA);
    expect(existsSync(env!.MOZ_APP_DATA)).toBe(true);
    expect(process.env.MOZ_APP_DATA).toBe(original);
    child.emit("disconnected");
    expect(existsSync(env!.MOZ_APP_DATA)).toBe(false);
    expect(existsSync(env!.MOZ_LOCAL_APP_DATA)).toBe(false);
  });
  test("removes app data on failed launch", async () => {
    let dir = "";
    const engine = { executablePath: () => "/firefox", launch: async (options: { env: Record<string, string> }) => { dir = options.env.MOZ_APP_DATA; throw new Error("launch failure"); } } as unknown as BrowserType;
    await expect(launchPackedBrowserV1(engine, "firefox", "darwin")).rejects.toThrow("launch failure");
    expect(dir).not.toBe("");
    expect(existsSync(dir)).toBe(false);
  });
  test("does not alter other engines or platforms", async () => {
    const seen: unknown[] = [];
    const engine = { executablePath: () => "/missing-executable", launch: async (options: unknown) => { seen.push(options); return new EventEmitter(); } } as unknown as BrowserType;
    await launchPackedBrowserV1(engine, "firefox", "linux");
    await launchPackedBrowserV1(engine, "chromium", "darwin");
    await launchPackedBrowserV1(engine, "webkit", "darwin");
    expect(seen).toEqual([{ headless: true }, { headless: true, channel: "chrome" }, { headless: true }]);
  });
});
