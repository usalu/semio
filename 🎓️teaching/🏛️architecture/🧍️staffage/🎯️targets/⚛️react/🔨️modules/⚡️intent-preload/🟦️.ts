/** ⚡️ Delegates speculative navigation work to the reader's active pointer or focus. */
const MARKER = "[data-staffage-preload]";
const DELAY_MS = 120;
const ACTIVE_LIMIT = 2;
/** 🪶️ Lets release recovery distinguish failed speculation from a failed navigation. */
export const SPECULATION_FAILED_EVENT = "staffage:speculation-failed";
/** 🧭️ Allows recovery when a reader opens a destination while its warm request is active. */
export const REQUIRED_PRELOAD_FAILED_EVENT = "staffage:required-preload-failed";
/** ⏳️ Lets a rejected import remain recoverable while its catalog fallback finishes. */
export const PRELOAD_FALLBACK_EVENT = "staffage:preload-fallback";
/** 🔖️ Identifies a fresh document opened by the static recovery page. */
export const RECOVERY_REVISION_ATTRIBUTE = "data-staffage-recovery";
/** 🔬️ Names the release document's asset viewer entry point. */
export const ASSET_DETAIL_MODULE_META = "staffage-asset-detail-module";
/** 🖥️ Names the layered overview entry point in the release document. */
export const DESKTOP_OVERVIEW_MODULE_META = "staffage-desktop-module";
/** 📱️ Names the phone catalog entry point in the release document. */
export const PHONE_CATALOG_MODULE_META = "staffage-phone-catalog-module";

/** 🧭️ Gives a failed module a fresh URL so browsers retry a cached network failure. */
export function recoveredModuleUrl(meta: string, retry: boolean): string | undefined {
  const revision = retry ? crypto.randomUUID() : document.documentElement.getAttribute(RECOVERY_REVISION_ATTRIBUTE);
  if (!revision) return undefined;
  const path = document.head.querySelector<HTMLMetaElement>(`meta[name="${meta}"]`)?.content;
  if (!path) return undefined;
  const url = new URL(path, document.baseURI);
  url.searchParams.set("staffage-recovery", revision);
  return url.href;
}

type Warm = (key: string, signal: AbortSignal) => Promise<unknown>;
type Channel = "pointer" | "focus" | "touch";

/** 🛟️ Marks an error consumed by navigation so it can recover even when shared with a warm request. */
export function requirePreloadRecovery(error: unknown): void {
  if (typeof window !== "undefined" && typeof error === "object" && error !== null) window.dispatchEvent(new CustomEvent(REQUIRED_PRELOAD_FAILED_EVENT, { detail: error }));
}

type FallbackOutcome = "recovered" | "failed" | "cancelled";

/** 🤝️ Holds the recovery decision for this consumer and reports its eventual outcome. */
export function deferPreloadRecovery(error: unknown): ((outcome: FallbackOutcome) => void) | undefined {
  if (typeof window === "undefined" || typeof error !== "object" || error === null) return;
  const token = {};
  const announce = (outcome: "pending" | FallbackOutcome): void => {
    window.dispatchEvent(new CustomEvent(PRELOAD_FALLBACK_EVENT, { detail: { error, token, outcome } }));
  };
  announce("pending");
  return announce;
}

/** 📶️ Avoid speculative transfer when the browser signals a constrained connection. */
export function permitsIntentPreload(): boolean {
  const connection = (navigator as Navigator & { connection?: { saveData?: boolean; effectiveType?: string } }).connection;
  return navigator.onLine && connection?.saveData !== true && connection?.effectiveType !== "2g" && connection?.effectiveType !== "slow-2g";
}

function destination(target: EventTarget | null): HTMLElement | null {
  if (!(target instanceof Element)) return null;
  const element = target.closest<HTMLElement>(MARKER);
  return element?.closest("[inert], [aria-hidden=true]") ? null : element;
}

/** 👂️ Starts one destination after sustained intent and cancels queued or active work on departure. */
export function watchIntentPreload(document: Document, warm: Warm, allowed = permitsIntentPreload): () => void {
  let active: { key: string; channels: Set<Channel>; controller: AbortController; timer: ReturnType<typeof setTimeout> | null; started: boolean } | undefined;
  let running = 0;
  let queued: (() => void) | undefined;
  const stop = (): void => {
    queued = undefined;
    if (!active) return;
    if (active.timer !== null) clearTimeout(active.timer);
    active.controller.abort();
    active = undefined;
  };
  const enter = (channel: Channel, target: EventTarget | null): void => {
    const key = destination(target)?.dataset.staffagePreload;
    if (!key || !allowed()) return;
    if (active?.key !== key) {
      stop();
      active = { key, channels: new Set(), controller: new AbortController(), timer: null, started: false };
    }
    const job = active;
    job.channels.add(channel);
    const launch = (): void => {
      if (job.timer !== null) clearTimeout(job.timer);
      job.timer = null;
      if (job.started || job.controller.signal.aborted || !allowed()) return;
      if (running >= ACTIVE_LIMIT) {
        queued = launch;
        return;
      }
      job.started = true;
      running++;
      void warm(job.key, job.controller.signal).catch((error: unknown) => {
        if (typeof error === "object" && error !== null) document.defaultView?.dispatchEvent(new CustomEvent(SPECULATION_FAILED_EVENT, { detail: error }));
      }).finally(() => {
        running--;
        const next = queued;
        queued = undefined;
        next?.();
      });
    };
    if (channel === "touch") launch();
    else if (!job.started && job.timer === null) job.timer = setTimeout(launch, DELAY_MS);
  };
  const leave = (channel: Channel, target: EventTarget | null, related?: EventTarget | null): void => {
    const previous = destination(target)?.dataset.staffagePreload;
    if (!active || active.key !== previous || previous === destination(related ?? null)?.dataset.staffagePreload) return;
    active.channels.delete(channel);
    if (!active.channels.size) stop();
  };
  const over = (event: PointerEvent): void => { if (event.pointerType !== "touch") enter("pointer", event.target); };
  const out = (event: PointerEvent): void => leave("pointer", event.target, event.relatedTarget);
  const focus = (event: FocusEvent): void => { if (event.target === destination(event.target)) enter("focus", event.target); };
  const blur = (event: FocusEvent): void => { if (event.target === destination(event.target)) leave("focus", event.target); };
  const press = (event: PointerEvent): void => { if (event.pointerType === "touch") enter("touch", event.target); };
  const release = (event: PointerEvent): void => leave("touch", event.target);
  document.addEventListener("pointerover", over);
  document.addEventListener("pointerout", out);
  document.addEventListener("focusin", focus);
  document.addEventListener("focusout", blur);
  document.addEventListener("pointerdown", press);
  document.addEventListener("pointerup", release);
  document.addEventListener("pointercancel", release);
  document.defaultView?.addEventListener("hashchange", stop);
  return () => {
    stop();
    document.removeEventListener("pointerover", over);
    document.removeEventListener("pointerout", out);
    document.removeEventListener("focusin", focus);
    document.removeEventListener("focusout", blur);
    document.removeEventListener("pointerdown", press);
    document.removeEventListener("pointerup", release);
    document.removeEventListener("pointercancel", release);
    document.defaultView?.removeEventListener("hashchange", stop);
  };
}
