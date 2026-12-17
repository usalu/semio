/** 🌐️ Asset-only pages use their own host; the app keeps its apex. */
export const PLAY_ASSET_PAGE_SUFFIX = "assets.semio-tech.com";

/** 🌐️ Resolves the published host for one Play page family. */
export function playPageHost(name: string, apex: string): string {
  return name === "play" ? apex : `${name}.${PLAY_ASSET_PAGE_SUFFIX}`;
}
