/** 👷️ Composes the existing plugin broker before pinned static routing without registering a worker. */
export function composeOriginFetch({ origin, broker, staticRuntime, versionRuntime, contextForEvent }) {
  if (new URL(origin).origin !== origin || typeof broker?.serve !== "function" || typeof staticRuntime?.claims !== "function" ||
      typeof versionRuntime?.route !== "function" || typeof contextForEvent !== "function") throw new Error("invalid composed origin routes");
  return event => {
    const request = event.request, url = new URL(request.url);
    if (url.origin === origin && request.method === "GET" && url.pathname.startsWith("/_semio/plugin-modules/")) {
      event.respondWith(Promise.resolve().then(() => broker.serve(request)));
      return true;
    }
    if (!staticRuntime.claims(request)) return false;
    event.respondWith(Promise.resolve().then(async () => versionRuntime.route(request, await contextForEvent(event))));
    return true;
  };
}
