/** 🏠 Validates editor recovery links with an independent HTML and URL implementation. */
import { expect, test } from "bun:test";
import { JSDOM } from "jsdom";
import cases from "./ifc-pages-recovery-cases.json";

const file = process.env.IFC_RECOVERY_HTML ?? "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/404.html";
const html = await Bun.file(file).text();
for (const candidate of cases) {
  test(candidate.name, () => {
    const { window } = new JSDOM(html, { url: candidate.url, runScripts: "dangerously" });
    try {
      const links = Array.from(window.document.querySelectorAll<HTMLAnchorElement>("main a"));
      expect(links.map(link => link.textContent?.trim())).toEqual(["Open IFC editor", "IFC-Editor öffnen"]);
      expect(links.map(link => link.href)).toEqual([candidate.expected, candidate.expected]);
    } finally {
      window.close();
    }
  });
}
