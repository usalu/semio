import { test as base, type BrowserContext } from "@playwright/test";

export { expect } from "@playwright/test";
export type { BrowserContext, Page } from "@playwright/test";

/** 🛣️ Installs the production acceptance adapter for exact published CDN origins. */
export async function installPublishedPlayRoutes(context: BrowserContext, origins: Readonly<Record<string, string>>): Promise<void> {
  if (Object.keys(origins).length === 0) return;
  const { installPublishedPlayRoutes: install } = await import("../🟦️.ts");
  await install(context, origins);
}

/** 🎭 Exercises baked CDN URLs through the corresponding emitted static page. */
export const test = base.extend<{ publishedPages: void }>({
  publishedPages: [async ({ context }, use) => {
    const origins = JSON.parse(process.env.PLAY_E2E_RELEASE_ORIGINS ?? "{}") as Record<string, string>;
    await installPublishedPlayRoutes(context, origins);
    await use();
  }, { auto: true }],
});
