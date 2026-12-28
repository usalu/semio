/** 🛡️ Announces a packed site's waiting service worker while leaving its release to the browser. */
import policy from "./🔣️.json" with { type: "json" };

type Language = keyof typeof policy.texts;
type Browser = Pick<Navigator, "language" | "languages"> & { readonly serviceWorker?: ServiceWorkerContainer };

/** 🔔️ Registers the root module worker and offers a dismissible notice when an update is held. */
export async function installHeldUpdateNoticeV1(page: Document = document, browser: Browser = navigator): Promise<void> {
  let services: ServiceWorkerContainer, registration: ServiceWorkerRegistration;
  try {
    if (!browser.serviceWorker) return;
    services = browser.serviceWorker;
    registration = await services.register(policy.worker, policy.registration as RegistrationOptions);
  } catch { return; }

  const script = new URL(policy.worker, page.URL).href;
  const preferred = (browser.languages ?? [browser.language]).map(tag => tag.slice(0, 2).toLowerCase())
    .find((tag): tag is Language => Object.hasOwn(policy.texts, tag));
  const languages: readonly Language[] = preferred === undefined ? ["en", "de"] : [preferred];
  const watched = new WeakSet<ServiceWorker>();
  let shown: ServiceWorker | null = null, dismissed: ServiceWorker | null = null;
  let notice: HTMLElement | undefined;
  const reconcile = (): void => {
    for (const worker of [registration.installing, registration.waiting]) {
      if (worker === null || watched.has(worker)) continue;
      watched.add(worker);
      worker.addEventListener("statechange", reconcile);
    }
    const waiting = registration.active ? registration.waiting : null;
    const next = waiting?.scriptURL === script && waiting.state === "installed" ? waiting : null;
    if (shown === next) return;
    notice?.remove();
    notice = undefined;
    shown = next;
    if (next === null || next === dismissed || !page.body) return;

    const root = page.createElement("div"), status = page.createElement("span"), dismiss = page.createElement("button");
    root.id = policy.noticeId;
    root.style.cssText = "position:fixed;inset-block-start:8px;inset-inline-end:8px;z-index:2147483645;display:flex;flex-wrap:wrap;gap:8px 12px;align-items:center;max-inline-size:min(28rem,calc(100vw - 16px));box-sizing:border-box;font:14px system-ui,sans-serif;background:Canvas;color:CanvasText;color-scheme:light dark;border:1px solid CanvasText;padding:8px 12px";
    status.setAttribute("role", "status");
    status.setAttribute("aria-live", "polite");
    status.setAttribute("aria-atomic", "true");
    dismiss.type = "button";
    dismiss.style.cssText = "font:inherit;padding:8px 16px;min-height:44px";
    const returnFocus = page.activeElement as HTMLElement | null;
    dismiss.addEventListener("click", () => {
      const focused = page.activeElement === dismiss;
      dismissed = next;
      root.remove();
      notice = undefined;
      if (focused && returnFocus?.isConnected) returnFocus.focus?.();
    });
    root.append(status, dismiss);
    page.body.append(root);
    notice = root;
    const say = (element: HTMLElement, key: "waiting" | "dismiss"): void => {
      for (const [index, language] of languages.entries()) {
        if (index > 0) element.append(" / ");
        const line = page.createElement("span");
        line.lang = language;
        line.textContent = policy.texts[language][key];
        element.append(line);
      }
    };
    say(status, "waiting");
    say(dismiss, "dismiss");
  };
  registration.addEventListener("updatefound", reconcile);
  services.addEventListener("controllerchange", reconcile);
  reconcile();
}
