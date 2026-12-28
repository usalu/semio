/** 🧭️ The routes and icons shared by the desktop grid and the phone index. */
import { CATEGORIES, type CategoryId } from "@teaching/staffage";
import type { IconName } from "../../🪟️chrome/🟦️.tsx";
import type { Route } from "../../🗺️routing/🟦️.ts";

/** 🗺️ The pages of the archive in cell order. */
export const ROOT_PAGES = ["all", ...CATEGORIES, "collections", "compare", "playground"] as const;
export type RootPage = (typeof ROOT_PAGES)[number];

export const isCategory = (id: string): id is CategoryId => (CATEGORIES as readonly string[]).includes(id);

/** 🧭️ The address a root page opens. */
export function routeOfRootPage(id: string): Route {
  if (isCategory(id)) return { page: "category", category: id };
  if (id === "collections") return { page: "collections", collection: null };
  if (id === "compare" || id === "playground" || id === "all") return { page: id };
  return { page: "overview" };
}

export const CATEGORY_ICONS: Readonly<Record<CategoryId, IconName>> = { humans: "user", vegetation: "sparkles", animals: "hand", furniture: "layout", appliances: "plug", objects: "box", vehicles: "wrench", machinery: "cpu", components: "building", houses: "home" };
