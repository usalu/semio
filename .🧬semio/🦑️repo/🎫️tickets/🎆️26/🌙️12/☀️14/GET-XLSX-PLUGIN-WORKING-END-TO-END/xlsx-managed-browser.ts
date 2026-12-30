import { mkdirSync, mkdtempSync, rmSync } from "node:fs";
import { join } from "node:path";
import type { BrowserType, LaunchOptions } from "playwright";

/** 🦊 Starts managed Firefox with test-owned application data on macOS. [Firefox startup](https://bugzilla.mozilla.org/show_bug.cgi?id=2060476) */
export async function launchManagedBrowser(browser: BrowserType, options: LaunchOptions = {}) {
  const env = options.env ?? process.env;
  if (process.platform !== "darwin" || browser.name() !== "firefox" || env.CFFIXED_USER_HOME) {
    return browser.launch(options);
  }
  const output = join(import.meta.dir, "🗑️generated");
  mkdirSync(output, { recursive: true });
  const home = mkdtempSync(join(output, "f-"));
  const clean = () => rmSync(home, { recursive: true, force: true });
  try {
    for (const directory of ["Downloads", "Library/Application Support", "Library/Caches"]) {
      mkdirSync(join(home, directory), { recursive: true });
    }
    const instance = await browser.launch({ ...options, env: { ...env, CFFIXED_USER_HOME: home } });
    const close = instance.close.bind(instance);
    instance.close = async (...args) => {
      try {
        await close(...args);
      } finally {
        clean();
      }
    };
    return instance;
  } catch (error) {
    clean();
    throw error;
  }
}
