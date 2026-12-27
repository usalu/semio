import type { AppRole, ShellBrand, resolvePlaygroundBoot } from "@semio-tech/framework";
import type { admitPluginCatalogV1 } from "../../🔌️plugin/📇️registry/🟦️.ts";
import type { bootFrameworkOsDev } from "../🟦️.ts";
import type { siteNavigationV1 } from "../🌐️site/🟦️.ts";

export type RendererBootInputV1 = Readonly<{
  options: Parameters<typeof bootFrameworkOsDev>[0];
  rows: ReturnType<typeof admitPluginCatalogV1>;
  plugin: ReturnType<typeof resolvePlaygroundBoot>["variant"];
  plugins: ReturnType<typeof resolvePlaygroundBoot>["plugins"];
  appId: string | undefined;
  appRole: AppRole | undefined;
  locks: Readonly<{ exampleId?: string; locale?: string; terminology?: string; themeId?: string; appearance?: string }>;
  defaults: Readonly<{ exampleId?: string }>;
  brand: ShellBrand | undefined;
  siteNavigation: ReturnType<typeof siteNavigationV1> | undefined;
}>;
