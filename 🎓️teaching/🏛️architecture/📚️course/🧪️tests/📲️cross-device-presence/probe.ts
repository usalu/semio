import { audit } from "../../../../../🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/📐️audit.mjs";
import { judged } from "../../../../../🧰️framework/🛍️products/📚️course/🧪️tests/🧬️idiom/🏃️run.mjs";
import { enter, expect, handle, test } from "../../🎭️e2e/🚶️learner/🟦️.ts";
for (const width of [375, 390]) for (const scheme of ["light", "dark"] as const) {
  test(`seams ${width} ${scheme}`, async ({ device }) => {
    const phone = await device("de", undefined, { viewport: { width, height: 844 }, isMobile: true, hasTouch: true });
    await phone.page.emulateMedia({ colorScheme: scheme });
    const other = await device("en");
    await enter(phone, { kind: "pseudonym", handle: handle("Probe") }, true);
    await enter(other, { kind: "pseudonym", handle: handle("Other") }, true);
    await phone.page.waitForTimeout(2000);
    await phone.page.locator("[data-presence-roster-trigger]").click();
    await phone.page.waitForTimeout(800);
    const r = await phone.page.evaluate(audit as never, judged as never) as Record<string, unknown>;
    const { cells, drawn, ...rest } = r as never as { cells: unknown[]; drawn: unknown[] } & Record<string, unknown>;
    const geo = await phone.page.evaluate(() => { const b = (s: string) => { const e = document.querySelector(s); if (!e) return null; const r = e.getBoundingClientRect(); return [r.x, r.y, r.width, r.height]; }; return { footer: b("[data-presence-footer]"), menu: b("[data-presence-menu]"), trigger: b("[data-presence-roster-trigger]") }; });
    console.log("SEAM", width, scheme, JSON.stringify({ geo, float: rest.float, double: rest.double, radius: rest.radius, shadow: rest.shadow, gap: rest.gap, inset: rest.inset, frame: rest.frame, overlay: rest.overlay, target: rest.target }));
    await phone.page.keyboard.press("Escape");
    expect(true).toBe(true);
  });
}
