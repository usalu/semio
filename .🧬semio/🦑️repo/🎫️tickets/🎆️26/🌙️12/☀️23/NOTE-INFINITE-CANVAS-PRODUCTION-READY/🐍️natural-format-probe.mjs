import { journey, openFile } from "./🐍️journey-lib.mjs";

const cases = [
  { name: "example.md", mimeType: "text/markdown", buffer: Buffer.from("# Probe document\n\nMarkdown opening probe.\n") },
  { name: "example.pdf", mimeType: "application/pdf", buffer: Buffer.from("%PDF-1.4\n%%EOF\n") },
];
for (const file of cases) {
  await journey(`natural-${file.name.split(".").at(-1)}`, async (page, { check, lines }) => {
    await page.evaluate(() => { window.__notices = []; new MutationObserver(() => { for (const el of document.querySelectorAll("[data-semio-transient-notice]")) window.__notices.push(el.textContent); }).observe(document.body, { childList: true, subtree: true, characterData: true }); });
    await openFile(page, file);
    await page.waitForTimeout(15000);
    const text = await page.locator("body").innerText();
    const notices = await page.locator("[data-semio-transient-notice]").allInnerTexts();
    const observed = await page.evaluate(() => [...new Set(window.__notices)]);
    console.log("RESULT", file.name, JSON.stringify({ notices, observed, text: text.slice(0, 4000), lines: lines.filter((line) => /refus|error|fault|activat/i.test(line)) }));
    check("unavailable editor reports a specific refusal", observed.some((notice) => notice?.includes(`No editor for “${file.name}”`)), observed);
  });
}
