/** 📱️ The phone catalog's list and detail routes. */
import type { ReactElement } from "react";
import type { Route } from "../../🗺️routing/🟦️.ts";
import { PhoneAssetPage, PhoneBrowsePage } from "../../🗃️browse/🟦️.tsx";

export type PhoneCatalogRoute = Extract<Route, { page: "all" | "category" | "asset" }>;

/** 📖️ Opens the requested phone list or individual detail. */
export function PhoneCatalogPage({ route }: { readonly route: PhoneCatalogRoute }): ReactElement {
  if (route.page === "asset") return <PhoneAssetPage key={`${route.category}/${route.asset}`} id={route.asset} category={route.category} />;
  if (route.page === "category") return <PhoneBrowsePage key={route.category} category={route.category} />;
  return <PhoneBrowsePage />;
}
