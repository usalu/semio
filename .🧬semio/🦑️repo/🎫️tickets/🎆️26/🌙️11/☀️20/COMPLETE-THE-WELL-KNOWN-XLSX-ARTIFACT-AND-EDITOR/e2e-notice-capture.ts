/** 🔔 Collects transient notices through the React DOM and native accessibility contracts. */
export function captureShellNotices(): void {
  const events: string[] = [];
  (window as unknown as {__notices: string[]}).__notices = events;
  const reactNotices = new WeakMap<Element, string>();
  let nativeNotices = new Map<string, string>();
  function capture() {
    for (const element of document.querySelectorAll("[data-semio-transient-notice]")) {
      const code = element.getAttribute("data-notice-code");
      if (!code) continue;
      const event = code + "|" + (element.textContent ?? "").trim();
      if (reactNotices.get(element) !== event) {
        reactNotices.set(element, event);
        events.push(event);
      }
    }
    const observed = new Map<string, string>();
    for (const element of document.querySelectorAll('[data-semio-wgpu-accessibility] [data-window="shell.chrome"][data-node-key="shell.notice"]')) {
      const description = element.getAttribute("aria-describedby");
      const code = description ? document.getElementById(description)?.textContent?.trim() : undefined;
      const message = element.getAttribute("aria-label");
      if (!code || !message) continue;
      const mount = element.closest("[data-semio-wgpu-accessibility]")?.id ?? "";
      const event = code + "|" + message;
      observed.set(mount, event);
      if (nativeNotices.get(mount) !== event) events.push(event);
    }
    nativeNotices = observed;
  }
  new MutationObserver(capture).observe(document, {childList: true, subtree: true, attributes: true, characterData: true});
  capture();
}
