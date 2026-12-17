import type { Page } from "playwright";
import { archiveGateHeaders } from "./journey-archive-gate.ts";

/** 🔎️ Collects the document event and renderer ownership decision for focused Escape. */
export async function instrumentEditingEscape(page: Page) {
  await page.addInitScript(() => {
    const target = window as Window & { semioJourneyEscape?: unknown[] };
    const events: unknown[] = target.semioJourneyEscape = [];
    for (const stage of ["preventDefault", "stopPropagation", "stopImmediatePropagation"] as const) {
      const delegate = Event.prototype[stage];
      Event.prototype[stage] = function (this: Event) {
        if (this instanceof KeyboardEvent && this.key === "Escape") {
          events.push({ stage, stack: new Error().stack?.split("\n").slice(1, 7) });
        }
        delegate.call(this);
      };
    }
    const record = (stage: string) => (event: KeyboardEvent) => {
      if (event.key !== "Escape") return;
      const element = event.target instanceof Element ? event.target : null;
      const path = event.composedPath().filter((node): node is Element => node instanceof Element).slice(0, 7).map(node => ({
        tag: node.tagName,
        id: node.id,
        slot: node.getAttribute("data-slot"),
        tabIndex: node.getAttribute("tabindex"),
        role: node.getAttribute("role"),
        surface: node.getAttribute("data-surface-id"),
      }));
      events.push({ stage, prevented: event.defaultPrevented, path, windowId: element?.closest('[data-slot="window"]')?.id });
    };
    window.addEventListener("keydown", record("window capture"), true);
    document.addEventListener("keydown", record("document capture"), true);
    window.addEventListener("keydown", record("window bubble"));
  });
  const matches = (url: URL) => decodeURI(url.pathname).endsWith("/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx");
  await page.route(matches, async route => {
    const response = await route.fetch();
    let source = await response.text();
    const guard = "if (event.defaultPrevented || controlOwnsKeyboardEvent(event)) return;";
    const escape = 'if (event.key === "Escape") {';
    if (source.split(guard).length !== 2 || source.split(escape).length !== 2) throw new Error("focused Escape diagnostic seam changed");
    source = source.replace(guard, `if (event.key === "Escape") window.semioJourneyEscape?.push({ stage: "app guard", prevented: event.defaultPrevented, control: controlOwnsKeyboardEvent(event), activeWindow: activeWindowIdRef.current }); ${guard}`);
    source = source.replace(escape, `${escape} window.semioJourneyEscape?.push({ stage: "app after guard", targetWindow: focusedWindowId, mounted, activeUtilities: activeUtilityByWindowIdRef.current });`);
    await route.fulfill({ response, body: source, headers: archiveGateHeaders(response.headers()) });
  });
}
