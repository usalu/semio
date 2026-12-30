/** 🧰️ A localized Flow profile, with clipboard permission overrides for the full interactive suite. */
export function flowBrowserContextOptions(language: "en" | "de", clipboard = true) {
  return {
    locale: language === "de" ? "de-DE" : "en-US",
    viewport: { width: 1600, height: 1000 },
    acceptDownloads: true,
    ...(clipboard ? { permissions: ["clipboard-read", "clipboard-write"] } : {}),
  };
}
