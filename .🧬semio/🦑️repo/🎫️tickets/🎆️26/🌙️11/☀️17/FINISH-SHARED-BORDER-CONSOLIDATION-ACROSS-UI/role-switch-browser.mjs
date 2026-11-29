import assert from "node:assert/strict";
import { chromium } from "playwright";

const browser = await chromium.launch({ channel: "chrome", headless: true });
try {
  for (const appName of ["PDF", "Drawing"]) {
    for (const width of [1440, 768, 375]) {
      const page = await browser.newPage({ viewport: { width, height: 900 } });
      page.on("pageerror", (error) => console.error("PAGEERROR", error.message));
      await page.goto("http://127.0.0.1:5487/?locale=en");
      await page.evaluate(async ([directory, name]) => {
        const fixture = await import("/@fs" + encodeURI(directory) + "/second-shell-browser.tsx?t=role");
        fixture.show(name);
      }, [import.meta.dirname, appName]);
      const navbar = page.locator('[data-navbar-fixture] [data-slot="navbar"]');
      const roleGroup = navbar.getByRole("group", { name: "Surface role" });
      await roleGroup.waitFor();
      assert.equal(await roleGroup.count(), 1);
      const roleBounds = await roleGroup.locator("button").evaluateAll(buttons => buttons.map(button => {
        const { left, right, width } = button.getBoundingClientRect();
        return { left, right, width };
      }));
      if (width < 768) {
        assert.equal(roleBounds.length, 2);
        for (const button of roleBounds) assert.ok(button.width >= 32, `${appName}: mobile role button is ${button.width}px wide`);
        assert.ok(Math.abs(roleBounds[0].right - roleBounds[1].left) < 0.02, `${appName}: mobile role buttons share an edge`);
      }
      for (const [previousRole, nextRole] of [["Editor", "Viewer"], ["Viewer", "Editor"]]) {
        const previousButton = roleGroup.getByRole("button", { name: previousRole, exact: true });
        const nextButton = roleGroup.getByRole("button", { name: nextRole, exact: true });
        assert.equal(await previousButton.count(), 1);
        assert.equal(await nextButton.count(), 1);
        assert.equal(await previousButton.getAttribute("aria-pressed"), "true");
        await nextButton.click();
        assert.equal(await nextButton.getAttribute("aria-pressed"), "true");
        assert.equal(await previousButton.getAttribute("aria-pressed"), "false");
      }
      assert.equal(await navbar.locator('[data-slot="surface-role-chip"]').count(), 0);
      assert.equal(await navbar.locator('[data-slot="surface-mode-chip"]').count(), 0);
      const text = await navbar.innerText();
      const groupLabels = await navbar.getByRole("group").evaluateAll((groups) => groups.map((group) => group.getAttribute("aria-label")));
      const buttonCount = await roleGroup.locator("button").count();
      console.log(appName, width, JSON.stringify({ text, groupLabels, buttonCount, roleBounds }));
      await page.close();
    }
  }
} finally {
  await browser.close();
}
