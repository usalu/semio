/** 🏷️ The document title of a page: what is shown first, the archive last, so a tab, a bookmark and a screen reader name the page itself.
 * @see https://www.w3.org/WAI/WCAG22/Understanding/page-titled.html */
import { useEffect, useSyncExternalStore } from "react";
import type { Language, Text } from "@teaching/staffage";
import type { Translate } from "../../🌐️i18n/🟦️.ts";
import type { Route } from "../🟦️.ts";

const PAGES = { overview: "nav.overview", all: "all.title", category: "nav.category", asset: "nav.asset", collections: "collections.title", compare: "compare.title", playground: "playground.title" } as const;

/** 🍂️ The season the plant of an asset page is shown in. */
export type TitleSeason = { readonly asset: string; readonly text: Text };

const seasons = new WeakMap<object, TitleSeason>();
const listeners = new Set<() => void>();
const subscribe = (listener: () => void): (() => void) => {
  listeners.add(listener);
  return () => void listeners.delete(listener);
};
const show = (owner: object, season: TitleSeason | undefined): void => {
  if (season === undefined) seasons.delete(owner);
  else seasons.set(owner, season);
  for (const listener of [...listeners]) listener();
};

/** 🪧️ Hands the season of the open asset page to whoever composes the title of `owner`, while it is shown. */
export function useTitleSeason(owner: object, asset: string, text: Text | undefined): void {
  useEffect(() => {
    if (text === undefined) return;
    show(owner, { asset, text });
    return () => show(owner, undefined);
  }, [owner, asset, text?.en, text?.de]);
}

/** 🪝️ The season to compose the title of `owner` with. */
export function useShownSeason(owner: object): TitleSeason | undefined {
  return useSyncExternalStore(subscribe, () => seasons.get(owner), () => undefined);
}

/** 🏷️ The titles the catalog knows replace the kind of page; an address it does not know keeps the kind. */
export function pageTitle(route: Route, manifest: { readonly entries: readonly { readonly id: string; readonly title: Text }[]; readonly categories: readonly { readonly id: string; readonly title: Text }[]; readonly collections: readonly { readonly id: string; readonly title: Text }[] } | null, language: Language, t: Translate, season?: TitleSeason): string {
  const category = route.page === "category" || route.page === "asset" ? manifest?.categories.find(({ id }) => id === route.category)?.title[language] : undefined;
  const asset = route.page === "asset" ? manifest?.entries.find(({ id }) => id === route.asset)?.title[language] : undefined;
  const collection = route.page === "collections" ? manifest?.collections.find(({ id }) => id === route.collection)?.title[language] : undefined;
  const own = route.page === "asset" ? [asset ?? t(PAGES.asset), category] : route.page === "category" ? [category ?? t(PAGES.category)] : [collection, t(PAGES[route.page])];
  const when = route.page === "asset" && route.asset === season?.asset ? season.text[language] : undefined;
  return [when, ...own, t("brand.title")].filter((part) => part !== undefined).join(" · ");
}
