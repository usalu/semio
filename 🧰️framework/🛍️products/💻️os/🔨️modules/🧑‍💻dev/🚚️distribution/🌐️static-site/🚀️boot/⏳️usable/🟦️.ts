/** ⏳️ Holds an application's entry module until its shell can be used, so the boot screen stays up instead of showing empty windows.
 * The boot screen awaits the entry module; a shell that reports a failure, or never becomes ready, rejects it with a short code the boot screen shows. */
export const USABLE_SELECTOR = "[data-semio-os-ready]";
export const USABLE_LIMIT_MS = 90_000;
/** 🚨️ The attribute a shell sets on its root when it cannot start, and the one carrying the reason. */
export const FAILED_ATTRIBUTE = "data-semio-os-error";
export const FAILED_DETAIL_ATTRIBUTE = "data-semio-os-error-detail";
export const TIMEOUT_CODE = "boot.timeout";

/** 🔖️ The first dotted, hyphenated fault code of a failure report (`plugin.guest-panic`), else `boot.failed`. */
export function bootFailureCodeV1(detail: string): string {
  return /(?<![\w./-])[a-z]+(?:-[a-z]+)*\.[a-z]+(?:-[a-z]+)+(?![\w./-])/u.exec(detail)?.[0] ?? "boot.failed";
}

export function whenUsable(root: Element, selector: string = USABLE_SELECTOR, limit: number = USABLE_LIMIT_MS): Promise<"usable"> {
  return new Promise((resolve, reject) => {
    const settle = (): boolean => {
      if (root.hasAttribute(FAILED_ATTRIBUTE)) finish(bootFailureCodeV1(root.getAttribute(FAILED_DETAIL_ATTRIBUTE) ?? ""));
      else if (root.querySelector(selector) !== null) finish();
      else return false;
      return true;
    };
    const finish = (code?: string) => {
      observer.disconnect();
      clearTimeout(timer);
      if (code === undefined) resolve("usable");
      else reject(Object.assign(new Error(code), { code }));
    };
    const Observer = root.ownerDocument.defaultView?.MutationObserver ?? MutationObserver;
    const observer = new Observer(settle);
    const timer = setTimeout(() => finish(TIMEOUT_CODE), limit);
    if (!settle()) observer.observe(root, { subtree: true, childList: true, attributes: true });
  });
}
