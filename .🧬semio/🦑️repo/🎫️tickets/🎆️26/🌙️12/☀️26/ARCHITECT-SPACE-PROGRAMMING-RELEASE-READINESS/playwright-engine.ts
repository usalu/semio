import { existsSync } from "node:fs";
import { chromium, firefox, webkit, type Browser } from "playwright";

export type AcceptanceEngineV1 = "chromium" | "webkit" | "firefox";

/** 🌐️ Selects an explicit managed engine or the existing default Chromium fallback. */
export function selectAcceptanceBrowserV1(selection: string | undefined, platform: string, available: boolean, chrome: boolean): Readonly<{ engine: AcceptanceEngineV1; channel?: "chrome" }> {
  if (selection !== undefined && selection !== "chromium" && selection !== "webkit" && selection !== "firefox") throw new Error("Invalid SEMIO_PLAYWRIGHT_ENGINE; choose chromium, webkit or firefox");
  if (selection !== undefined && !available) throw new Error(`Requested Playwright ${selection} browser is not installed`);
  if (selection !== undefined) return { engine: selection };
  return !available && platform === "darwin" && chrome ? { engine: "chromium", channel: "chrome" } : { engine: "chromium" };
}

/** 🚀️ Launches the selected Playwright engine without changing engines on failure. */
export async function launchAcceptanceBrowserV1(environment: Readonly<Record<string, string | undefined>> = process.env): Promise<Browser> {
  const selection = environment.SEMIO_PLAYWRIGHT_ENGINE;
  if (selection !== undefined && selection !== "chromium" && selection !== "webkit" && selection !== "firefox") throw new Error("Invalid SEMIO_PLAYWRIGHT_ENGINE; choose chromium, webkit or firefox");
  const browsers = { chromium, webkit, firefox };
  const engine = selection ?? "chromium";
  const choice = selectAcceptanceBrowserV1(selection, process.platform, existsSync(browsers[engine].executablePath()), existsSync("/Applications/Google Chrome.app"));
  return browsers[choice.engine].launch({ channel: choice.channel });
}
