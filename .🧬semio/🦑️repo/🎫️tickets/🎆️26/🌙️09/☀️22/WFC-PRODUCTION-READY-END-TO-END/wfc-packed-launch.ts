import { existsSync, rmSync } from "node:fs";
import { mkdir, mkdtemp } from "node:fs/promises";
import { join } from "node:path";
import type { BrowserType } from "playwright";

/** 🦊️ Launches the pinned browser with disposable macOS Firefox application data. */
export async function launchPackedBrowserV1(engine: BrowserType, name: "chromium" | "webkit" | "firefox", platform: NodeJS.Platform = process.platform) {
  const options = { headless: true, ...(name === "chromium" && !existsSync(engine.executablePath()) ? { channel: "chrome" } : {}) };
  if (name !== "firefox" || platform !== "darwin") return engine.launch(options);
  const generated = join(import.meta.dir, "🗑️generated");
  await mkdir(generated, { recursive: true });
  const directory = await mkdtemp(join(generated, "ff-"));
  const cleanup = () => {
    process.removeListener("exit", cleanup);
    rmSync(directory, { recursive: true, force: true });
  };
  process.once("exit", cleanup);
  try {
    const data = join(directory, "d"), cache = join(directory, "c");
    await Promise.all([mkdir(data), mkdir(cache)]);
    const browser = await engine.launch({ ...options, env: { ...process.env, MOZ_APP_DATA: data, MOZ_LOCAL_APP_DATA: cache } });
    browser.once("disconnected", cleanup);
    return browser;
  } catch (error) {
    cleanup();
    throw error;
  }
}
