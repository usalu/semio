/** 🏷️ The document title of a page: what is shown first, the archive last, so a tab, a bookmark and a screen reader name the page itself.
 * @see https://www.w3.org/WAI/WCAG22/Understanding/page-titled.html */
import type { Language, Text } from "@teaching/staffage";
import type { Translate } from "../../🌐️i18n/🟦️.ts";
import type { Route } from "../🟦️.ts";

const PAGES = { overview: "nav.overview", all: "all.title", category: "nav.category", asset: "nav.asset", collections: "collections.title", compare: "compare.title", playground: "playground.title" } as const;

/** 🏷️ The titles the catalog knows replace the kind of page; an address it does not know keeps the kind. */
export function pageTitle(route: Route, manifest: { readonly entries: readonly { readonly id: string; readonly title: Text }[]; readonly categories: readonly { readonly id: string; readonly title: Text }[]; readonly collections: readonly { readonly id: string; readonly title: Text }[] } | null, language: Language, t: Translate): string {
  const category = route.page === "category" || route.page === "asset" ? manifest?.categories.find(({ id }) => id === route.category)?.title[language] : undefined;
  const asset = route.page === "asset" ? manifest?.entries.find(({ id }) => id === route.asset)?.title[language] : undefined;
  const collection = route.page === "collections" ? manifest?.collections.find(({ id }) => id === route.collection)?.title[language] : undefined;
  const own = route.page === "asset" ? [asset ?? t(PAGES.asset), category] : route.page === "category" ? [category ?? t(PAGES.category)] : [collection, t(PAGES[route.page])];
  return [...own, t("brand.title")].filter((part) => part !== undefined).join(" · ");
}
