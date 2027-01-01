/** 🕹️ Opens a fresh profile in the installed browser selected for the release check. */
import { existsSync } from "node:fs";
import { chromium, firefox, webkit } from "playwright";

const browsers = { chromium, firefox, webkit };
const desktop = { width: 1280, height: 800 };

const locale = "en-US";
const chromiumOptions = () => existsSync(chromium.executablePath()) ? {} : { channel: "chrome" };

export async function launchBrowser(family = "chromium", firefoxHome, contextOptions = {}) {
  if (!Object.hasOwn(browsers, family)) throw new Error(`Unknown browser: ${family}`);
  const browser = await browsers[family].launch({
    ...(family === "chromium" ? chromiumOptions() : {}),
    ...(family === "firefox" && firefoxHome ? { env: { ...process.env, CFFIXED_USER_HOME: firefoxHome } } : {}),
  });
  try {
    const context = await browser.newContext({ viewport: desktop, locale, ...contextOptions });
    return { context, close: () => browser.close() };
  } catch (error) {
    await browser.close();
    throw error;
  }
}

export async function launchChromium(profile, viewport = desktop) {
  const context = await chromium.launchPersistentContext(profile, { ...chromiumOptions(), viewport, locale });
  try {
    const page = context.pages()[0] ?? await context.newPage();
    return { context, session: await context.newCDPSession(page) };
  } catch (error) {
    await context.close();
    throw error;
  }
}
