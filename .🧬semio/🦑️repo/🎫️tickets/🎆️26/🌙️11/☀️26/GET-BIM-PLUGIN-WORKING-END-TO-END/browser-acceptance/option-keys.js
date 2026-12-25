// ⌥️ A step for session.ts: do Option+letter shortcuts fire when the event carries the composed character, as macOS sends it? (shell, live)
await driver.boot(); await driver.addStorey(); const session = await page.context().newCDPSession(page);
const composed = { a: "å", b: "∫", c: "ç", e: "´", h: "˙", i: "ˆ", k: "˚", l: "¬", m: "µ", o: "ø", p: "π", r: "®", s: "ß", t: "†", u: "¨", v: "√" };
const line = () => page.evaluate(() => [...document.querySelectorAll('[data-slot="window-tool-announcement"]')].map((element) => element.innerText.trim()).filter(Boolean).join(" | "));
for (const [letter, key] of Object.entries(composed)) {
  await driver.show("plan"); await driver.idle(); const before = await line();
  for (const type of ["rawKeyDown", "keyUp"]) await session.send("Input.dispatchKeyEvent", { type, modifiers: 1, key, code: `Key${letter.toUpperCase()}`, windowsVirtualKeyCode: letter.toUpperCase().charCodeAt(0) });
  await page.waitForTimeout(700); log(`alt+${letter}`, before === (await line()) ? "no visible answer" : await line());
}
