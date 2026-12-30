/** 🧭 Records a bounded timeline for one shell page and detaches its browser listener when the session is disposed. */
export function trackSessionLifecycleV1(browser, context, page, now = Date.now, limit = 32) {
  const started = now(), events = [];
  const record = kind => { if (events.length === limit) events.shift(); events.push({ at: (now() - started) / 1000, kind }); };
  const disconnected = () => record("browser-disconnected");
  browser.once("disconnected", disconnected);
  page.on("crash", () => record("page-crash"));
  page.on("close", () => record("page-close"));
  context.once("close", () => record("context-close"));
  return { events, dispose: () => browser.off("disconnected", disconnected) };
}

/** 🧹 Releases a context created by this open operation when setup fails before session adoption. */
export async function closeUnadoptedContextV1(context, owned, adopted) {
  if (owned && !adopted && context) await context.close();
}
