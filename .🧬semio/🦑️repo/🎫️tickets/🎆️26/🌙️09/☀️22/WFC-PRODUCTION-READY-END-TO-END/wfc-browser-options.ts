import viewportCases from "./wfc-packed-viewport.json" with { type: "json" };

/** 🌐️ Identifies a browser supported by the packed probes. */
export function isPackedBrowserV1(name: string): name is "chromium" | "webkit" | "firefox" {
  return name === "chromium" || name === "webkit" || name === "firefox";
}

/** 📱️ Firefox receives touch and a narrow viewport without mobile device emulation. */
export function browserContextTouchV1(name: string, mobile: boolean, touch = mobile): { hasTouch: boolean; isMobile?: boolean } {
  return name === "firefox" ? { hasTouch: touch } : { isMobile: mobile, hasTouch: touch };
}

/** 🖥️ Selects the original default matrix or an explicitly requested viewport group. */
export function packedViewportCasesV1(requested?: string) {
  if (requested === undefined) return viewportCases.filter(row => row.default);
  if (requested === "tablet") return viewportCases.filter(row => row.name.startsWith("tablet-"));
  const selected = viewportCases.filter(row => row.name === requested);
  if (!selected.length) throw new Error("Unknown packed viewport");
  return selected;
}
