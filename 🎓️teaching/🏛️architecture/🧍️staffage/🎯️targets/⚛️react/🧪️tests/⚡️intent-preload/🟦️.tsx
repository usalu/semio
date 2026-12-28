/** ⚡️ Checks delegated preloading with Testing Library events and a fake clock. */
import { cleanup, fireEvent, render } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";
import { ASSET_DETAIL_MODULE_META, RECOVERY_REVISION_ATTRIBUTE, REQUIRED_PRELOAD_FAILED_EVENT, SPECULATION_FAILED_EVENT, recoveredModuleUrl, watchIntentPreload } from "../../🔨️modules/⚡️intent-preload/🟦️.ts";
import { STALE_CHUNK_BOOT_SCRIPT } from "../../../../🌐️site/🛟️recovery/🟦️.ts";

afterEach(() => { cleanup(); vi.useRealTimers(); });

it("keeps the normal module URL cacheable and gives recovery and retry fresh URLs", () => {
  const entry = document.createElement("meta");
  entry.name = ASSET_DETAIL_MODULE_META;
  entry.content = "/assets/detail-test.js";
  document.head.append(entry);
  try {
    expect(recoveredModuleUrl(ASSET_DETAIL_MODULE_META, false)).toBeUndefined();
    document.documentElement.setAttribute(RECOVERY_REVISION_ATTRIBUTE, "recovery-document");
    const recovery = new URL(recoveredModuleUrl(ASSET_DETAIL_MODULE_META, false)!);
    expect(recovery.pathname).toBe(entry.content);
    expect(recovery.searchParams.get("staffage-recovery")).toBe("recovery-document");
    const retry = new URL(recoveredModuleUrl(ASSET_DETAIL_MODULE_META, true)!);
    expect(retry.pathname).toBe(entry.content);
    expect(retry.searchParams.get("staffage-recovery")).not.toBe(recovery.searchParams.get("staffage-recovery"));
  } finally {
    document.documentElement.removeAttribute(RECOVERY_REVISION_ATTRIBUTE);
    entry.remove();
  }
});

it("ignores a passing pointer and warms a sustained keyboard destination once", () => {
  vi.useFakeTimers();
  const { getByRole } = render(<a href="#/plants/agave" data-staffage-preload="asset:agave">Agave <span>preview</span></a>);
  const link = getByRole("link");
  const warm = vi.fn(async (_key: string, _signal: AbortSignal) => {});
  const stop = watchIntentPreload(document, warm, () => true);
  try {
    fireEvent.pointerOver(link);
    fireEvent.pointerOut(link);
    vi.runAllTimers();
    expect(warm).not.toHaveBeenCalled();
    fireEvent.focusIn(link);
    fireEvent.pointerOver(link);
    fireEvent.pointerOver(link.querySelector("span")!, { relatedTarget: link });
    vi.runAllTimers();
    expect(warm).toHaveBeenCalledOnce();
    expect(warm.mock.calls[0]?.[0]).toBe("asset:agave");
    fireEvent.focusOut(link);
    expect(warm.mock.calls[0]?.[1].aborted).toBe(false);
    fireEvent.pointerOut(link);
    expect(warm.mock.calls[0]?.[1].aborted).toBe(true);
  } finally { stop(); }
});

it("leaves data-saving connections and inert background panes alone", () => {
  vi.useFakeTimers();
  const { getByText } = render(<><button data-staffage-preload="model:figure">Model</button><div inert><a data-staffage-preload="asset:agave">Agave</a></div></>);
  const warm = vi.fn();
  const stop = watchIntentPreload(document, warm, () => false);
  fireEvent.focusIn(getByText("Model"));
  vi.runAllTimers();
  stop();
  const enabled = watchIntentPreload(document, warm, () => true);
  fireEvent.pointerOver(getByText("Agave"));
  vi.runAllTimers();
  enabled();
  expect(warm).not.toHaveBeenCalled();
});

it("keeps at most two transfers active and runs only the latest queued destination", async () => {
  vi.useFakeTimers();
  const { getByText } = render(<>{["one", "two", "three", "four"].map((key) => <button key={key} data-staffage-preload={key}>{key}</button>)}</>);
  const requests = new Map<string, () => void>();
  const stop = watchIntentPreload(document, (key) => new Promise<void>((done) => requests.set(key, done)), () => true);
  try {
    for (const key of ["one", "two", "three", "four"]) {
      fireEvent.pointerOver(getByText(key));
      vi.runAllTimers();
    }
    expect([...requests.keys()]).toEqual(["one", "two"]);
    requests.get("one")!();
    await vi.runAllTimersAsync();
    expect([...requests.keys()]).toEqual(["one", "two", "four"]);
  } finally { stop(); requests.forEach((done) => done()); }
});

it.each([false, true])("recovers a failed warm request only when its destination was opened (%s)", (opened) => {
  vi.useFakeTimers();
  const target = new EventTarget();
  const replace = vi.fn();
  const storage = new Map<string, string>();
  const host = {
    addEventListener: target.addEventListener.bind(target),
    sessionStorage: { getItem: (key: string) => storage.get(key), setItem: (key: string, value: string) => storage.set(key, value) },
    location: { href: "https://staffage.example/#/playground", replace },
    crypto: { randomUUID: () => "nonce" },
  };
  new Function("window", STALE_CHUNK_BOOT_SCRIPT)(host);
  const error = new Error("Missing chunk");
  target.dispatchEvent(Object.assign(new Event("vite:preloadError"), { payload: error }));
  target.dispatchEvent(new CustomEvent(SPECULATION_FAILED_EVENT, { detail: error }));
  if (opened) target.dispatchEvent(new CustomEvent(REQUIRED_PRELOAD_FAILED_EVENT, { detail: error }));
  vi.runAllTimers();
  expect(replace).toHaveBeenCalledTimes(opened ? 1 : 0);
});
