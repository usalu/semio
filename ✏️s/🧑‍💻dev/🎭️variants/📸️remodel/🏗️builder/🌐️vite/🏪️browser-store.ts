/** 🏪️ A static Remodel release keeps its documents in the browser's canonical library. */
export function remodelBrowserStoreDefinesV1(environment: Readonly<Record<string, string | undefined>>): Record<string, string> {
  const localSite = environment.SEMIO_LOCAL_SITE === "1" || environment.SEMIO_STATIC_SITE === "1";
  return localSite ? { "import.meta.env.VITE_S_BROWSER_STORE": JSON.stringify("1") } : {};
}
