import type { Locator, Page } from "playwright";

/** 👆 Activates a visible control through Chromium’s trusted touch input. */
export async function tapThroughChromium(page: Page, target: Locator): Promise<void> {
  await target.scrollIntoViewIfNeeded({ timeout: 10_000 });
  const bounds = await target.boundingBox({ timeout: 10_000 });
  if (!bounds || bounds.width <= 0 || bounds.height <= 0) throw new Error("Touch control has no visible hit area");
  const touchPoints = [{ x: bounds.x + bounds.width / 2, y: bounds.y + bounds.height / 2 }];
  const session = await page.context().newCDPSession(page);
  try {
    await session.send("Emulation.setTouchEmulationEnabled", { enabled: true, maxTouchPoints: 1 });
    await session.send("Input.dispatchTouchEvent", { type: "touchStart", touchPoints });
    await session.send("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
  } finally {
    try { await session.send("Emulation.setTouchEmulationEnabled", { enabled: false }); }
    finally { await session.detach(); }
  }
}
