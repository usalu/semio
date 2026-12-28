/** 🚪️ Independent entry points for the desktop grid and phone catalog. */
import { useEffect, useLayoutEffect, useState, type ComponentType, type ReactElement } from "react";
import { useArchive } from "../../🧭️context/🟦️.tsx";
import { Button, Notice } from "../../🪟️chrome/🟦️.tsx";
import { DESKTOP_OVERVIEW_MODULE_META, PHONE_CATALOG_MODULE_META, recoveredModuleUrl, requirePreloadRecovery } from "../../⚡️intent-preload/🟦️.ts";
import type { Route } from "../../🗺️routing/🟦️.ts";
import type { PhoneCatalogRoute } from "../📱️catalog/🟦️.tsx";
import type { Breakpoint } from "../../🥞️levels/📏️breakpoint/🟦️.ts";

function routeModule<Props extends object, Module>(normal: () => Promise<Module>, viewOf: (module: Module) => ComponentType<Props>, meta: string) {
  let pending: Promise<ComponentType<Props>> | undefined;
  let ready: ComponentType<Props> | undefined;
  let retry = false;
  function warm(): Promise<ComponentType<Props>> {
    if (pending) return pending;
    const url = recoveredModuleUrl(meta, retry);
    const request: Promise<Module> = url === undefined ? normal() : import(/* @vite-ignore */ url);
    return pending = request.then((module) => {
      ready = viewOf(module);
      return ready;
    }, (error: unknown) => {
      pending = undefined;
      retry = true;
      throw error;
    });
  }
  function View({ page, onReady }: { readonly page: Props; readonly onReady?: () => void }): ReactElement {
    const { t } = useArchive();
    const [current, setCurrent] = useState<ComponentType<Props> | undefined>(() => ready);
    const [failed, setFailed] = useState(false);
    const Surface = current ?? ready;
    useEffect(() => {
      if (Surface !== undefined || failed) return;
      let active = true;
      void warm().then((component) => {
        if (active) setCurrent(() => component);
      }, (error: unknown) => {
        if (!active) return;
        requirePreloadRecovery(error);
        setFailed(true);
      });
      return () => { active = false; };
    }, [Surface, failed]);
    useLayoutEffect(() => { if (Surface !== undefined) onReady?.(); }, [Surface, onReady]);
    if (Surface !== undefined) return <Surface {...page} />;
    if (failed) return <Notice kind="error" title={t("state.workspaceFailed.title")} actions={<Button onClick={() => setFailed(false)}>{t("action.retry")}</Button>} />;
    return <Notice kind="loading" title={t("state.loading.title")} />;
  }
  return { warm, View };
}

export const desktopOverview = routeModule(() => import("../🖥️desktop/🟦️.tsx"), (module) => module.LayeredPages, DESKTOP_OVERVIEW_MODULE_META);
export const phoneCatalog = routeModule(() => import("../📱️catalog/🟦️.tsx"), (module) => module.PhoneCatalogPage, PHONE_CATALOG_MODULE_META);

/** 🗂️ The independently loaded phone list and detail addresses. */
export function isPhoneCatalog(route: Route): route is PhoneCatalogRoute {
  return route.page === "all" || route.page === "category" || route.page === "asset";
}

/** 🪶️ Prepares the initial surface while the archive manifest is loading. */
export function warmArchivePage(breakpoint: Breakpoint, route: Route): Promise<unknown> | undefined {
  if (breakpoint !== "mobile") return desktopOverview.warm();
  if (isPhoneCatalog(route)) return phoneCatalog.warm();
}
