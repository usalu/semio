/** 📲️ A phone, a tablet and a desktop in one class: each sees the others' cursors and follows them, and a touch on the phone shows on the others like a pointer and stays after the finger lifts. A cursor on a card the phone has scrolled away shows as a name pinned to its screen edge. The proctor may be shared, so the spec counts only its own three learners.
 * @see ../../🎭️e2e/🎚️config/🟦️.ts — why this spec runs with the other presence specs
 * @see ../../../../../🧰️framework/🛍️products/📚️course/🧪️tests/📲️cross-device-presence/🟦️.tsx — the same vectors in the client
 * @see https://playwright.dev/docs/emulation#devices */
import type { Page } from "@playwright/test";
import { boxOf, card, count, enter, expect, handle, openGrid, test, type Device } from "../../🎭️e2e/🚶️learner/🟦️.ts";

const PHONE = { viewport: { width: 390, height: 844 }, isMobile: true, hasTouch: true } as const;
const TABLET = { viewport: { width: 768, height: 1024 }, isMobile: false, hasTouch: true } as const;

/** 🔢️ How many learners the device counts online. */
async function online(device: Device): Promise<number> {
  return count(await device.page.locator("[data-presence-status]").innerText());
}

/** 🖱️ The cursor of the learner called `name` that the device draws. */
function cursorOf(device: Device, name: string): ReturnType<Page["locator"]> {
  return device.page.locator('[data-presence-layer] [data-peer="cursor"]').filter({ hasText: name });
}

/** 📍️ Whether the mark lies inside the window of its device. */
async function inside(device: Device, mark: ReturnType<Page["locator"]>): Promise<boolean> {
  const box = await boxOf(mark.locator(".course-peer-label"));
  const window = device.page.viewportSize()!;
  return box.x >= -1 && box.y >= -1 && box.x <= window.width + 1 && box.y <= window.height + 1;
}

/** 👣️ Follows the named learner through the footer: a phone opens its roster popover first, which following closes again. */
async function follow(device: Device, name: string): Promise<void> {
  const trigger = device.page.locator("[data-presence-roster-trigger]");
  const phone = await trigger.count() > 0;
  if (phone) await trigger.click();
  const button = device.page.locator(phone ? "[data-presence-menu] [data-follow-user]" : "[data-presence-footer] [data-follow-user]").filter({ hasText: name });
  await expect(button).toBeVisible();
  await expect(button).toBeEnabled();
  await button.click();
  await expect(device.page.locator("[data-following]")).toBeVisible();
  if (phone) await expect(device.page.locator("[data-presence-menu]")).toHaveCount(0);
}

/** ✋️ Stops following: a phone opens its roster popover for the one stop cell, the others use the footer's. */
async function stop(device: Device): Promise<void> {
  const trigger = device.page.locator("[data-presence-roster-trigger]");
  if (await trigger.count() > 0) {
    await expect(device.page.locator("[data-presence-footer] [data-follow-stop]")).toHaveCount(0);
    await trigger.click();
    await device.page.locator("[data-presence-menu] [data-follow-stop]").click();
  } else await device.page.locator("[data-follow-stop]").click();
  await expect(device.page.locator("[data-following]")).toHaveCount(0);
}

/** 🕳️ A point on the brand of the navbar: no card, control or link, so a finger there is a cursor on the page itself (the whole viewport). */
async function barePoint(device: Device): Promise<{ readonly x: number; readonly y: number }> {
  const box = await boxOf(device.page.locator("[data-course-brand]"));
  return { x: box.x + box.width / 2, y: box.y + box.height / 2 };
}

test("a phone, a tablet and a desktop see each other's cursors, touches and follow each other", async ({ device }) => {
  const [phoneName, tabletName, deskName] = [handle("Phone Pia"), handle("Tablet Tia"), handle("Desktop Dora")];
  const desk = await device("en");
  const phone = await device("de", undefined, PHONE);
  const tablet = await device("en", undefined, TABLET);
  await enter(desk, { kind: "pseudonym", handle: deskName }, true);
  await enter(phone, { kind: "pseudonym", handle: phoneName }, true);
  await enter(tablet, { kind: "pseudonym", handle: tabletName }, true);
  for (const each of [desk, phone, tablet]) await expect.poll(() => online(each)).toBeGreaterThanOrEqual(3);

  await test.step("the phone's footer is one roster cell; its popover lists the others as touch cells, each followable, and Escape gives the focus back", async () => {
    const trigger = phone.page.locator("[data-presence-roster-trigger]");
    await expect(phone.page.locator("[data-presence-footer] [data-follow-user]")).toHaveCount(0);
    await expect(trigger).toBeVisible();
    expect((await boxOf(trigger)).height).toBeGreaterThanOrEqual(44);
    await phone.page.screenshot({ path: "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS/🗑️generated/cross-device/phone-footer-closed.png" });
    await trigger.click();
    await phone.page.waitForTimeout(700);
    await phone.page.screenshot({ path: "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS/🗑️generated/cross-device/phone-roster-popover.png" });
    const buttons = phone.page.locator("[data-presence-menu] [data-follow-user]");
    for (const name of [deskName, tabletName]) {
      const cell = buttons.filter({ hasText: name });
      await expect(cell).toBeEnabled();
      expect((await boxOf(cell)).height).toBeGreaterThanOrEqual(44);
    }
    await phone.page.keyboard.press("Escape");
    await expect(phone.page.locator("[data-presence-menu]")).toHaveCount(0);
    await expect(trigger).toBeFocused();
  });

  await test.step("the desktop's cursor on a card shows on the phone and the tablet, pinned to the edge when that card is off their screen", async () => {
    await openGrid(desk);
    await card(desk.page, "board").locator("> *").first().hover({ position: { x: 12, y: 12 } });
    for (const seeing of [phone, tablet]) {
      const mark = cursorOf(seeing, deskName);
      await expect(mark.locator(".course-peer-label")).toBeVisible();
      await expect(mark).toHaveAttribute("data-anchor", "home:board");
      await expect.poll(async () => (await mark.getAttribute("data-edge")) !== null || (await inside(seeing, mark))).toBe(true);
      if (seeing === phone) { await phone.page.waitForTimeout(800); await phone.page.screenshot({ path: "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️23/ARCHITECTURE-COURSE-REDEPLOY-READINESS/🗑️generated/cross-device/phone-desktop-cursor-pinned.png" }); }
    }
  });

  await test.step("a touch on the phone shows on the desktop and the tablet and stays after the finger lifts", async () => {
    const spot = await barePoint(phone);
    await phone.page.touchscreen.tap(spot.x, spot.y);
    for (const seeing of [desk, tablet]) {
      const mark = cursorOf(seeing, phoneName);
      await expect(mark.locator(".course-peer-label")).toBeVisible();
      await expect(mark).toHaveAttribute("data-anchor", "viewport");
    }
    await phone.page.waitForTimeout(1_500);
    await expect(cursorOf(desk, phoneName).locator(".course-peer-label")).toBeVisible();
    await expect(cursorOf(tablet, phoneName).locator(".course-peer-label")).toBeVisible();
  });

  await test.step("the phone follows the desktop and stops", async () => {
    await follow(phone, deskName);
    await expect(phone.page.locator("[data-follow-screen]")).toBeVisible();
    await stop(phone);
  });

  await test.step("the desktop and the tablet follow the phone", async () => {
    await follow(desk, phoneName);
    await expect(desk.page.locator("[data-follow-screen]")).toBeVisible();
    await stop(desk);
    await follow(tablet, phoneName);
    await expect(tablet.page.locator("[data-follow-screen]")).toBeVisible();
    await stop(tablet);
  });
});
