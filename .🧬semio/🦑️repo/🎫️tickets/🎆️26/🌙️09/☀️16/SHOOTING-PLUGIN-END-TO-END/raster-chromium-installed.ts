/** 🧭️ Stands in for the provisioned Playwright Chromium with the installed Chrome when this machine has none. */
import type { Browser, LaunchOptions } from "playwright";

export async function launchChromium(options: Omit<LaunchOptions, "channel"> = {}): Promise<Browser> {
  const { chromium } = await import("playwright");
  return chromium.launch({ headless: true, ...options, channel: "chrome" });
}
