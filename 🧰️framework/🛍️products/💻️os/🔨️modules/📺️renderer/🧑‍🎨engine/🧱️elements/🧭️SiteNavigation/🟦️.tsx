import { DOCUMENT_TITLED_ATTRIBUTE_V1 } from "../🏛️ShellHost/🗂️local-documents/🟦️.ts";
import * as React from "../⚛️react-port/🟦️.ts";
import type { ShellLocale } from "@semio-tech/framework";
import { detectShellLocale, Icon, Popover, PopoverContent, PopoverTrigger, sharedBorderlessBoxProps, useUiTranslation, type NavbarItem } from "@semio-tech/ui-react";

type SiteTexts = Readonly<Record<ShellLocale, string>>;
/** 🧭️ The links of a static site's editor page, in every supported language. */
export type ShellSiteNavigationV1 = Readonly<{
  title: SiteTexts;
  label: SiteTexts;
  home: Readonly<{ href: string; name: SiteTexts }>;
  recovery: Readonly<{ title: SiteTexts; message: SiteTexts; reload: SiteTexts; back: SiteTexts }>;
  editors: readonly Readonly<{ href: string; name: SiteTexts; purpose: SiteTexts; current: boolean }>[];
}>;

/** 🧭️ The static site the mounted shell is one page of; `undefined` in every other host. */
export const ShellSiteContext = React.createContext<ShellSiteNavigationV1 | undefined>(undefined);

/** 🪧️ Whether this shell is a static site: no hub, no agents, no folders served to it, so their controls are left out. */
export const useShellSite = (): ShellSiteNavigationV1 | undefined => React.useContext(ShellSiteContext);

/** 🩺️ What a visitor of a static site reads when its editor stopped, with the two things that can help. */
export function ShellSiteRecovery({ navigation, pluginId }: Readonly<{ navigation: ShellSiteNavigationV1; pluginId: string }>): React.ReactElement | null {
  const { i18n } = useUiTranslation();
  const locale = detectShellLocale(i18n.language);
  if (!locale) return null;
  const { title, message, reload, back } = navigation.recovery;
  return (
    <div className="flex h-full min-h-0 flex-col items-center justify-center gap-double p-double text-center" role="alert" data-plugin-recovery={pluginId}>
      <p className="text-sm font-medium">{title[locale]}</p>
      <p className="max-w-prose text-sm text-muted-foreground">{message[locale]}</p>
      <div className="flex flex-wrap justify-center gap-double">
        <button {...sharedBorderlessBoxProps} type="button" className="px-double py-single underline underline-offset-4" onClick={() => window.location.reload()}>
          {reload[locale]}
        </button>
        {navigation.editors.length > 1 && (
          <a {...sharedBorderlessBoxProps} href={navigation.home.href} className="px-double py-single underline underline-offset-4">
            {back[locale]}
          </a>
        )}
      </div>
    </div>
  );
}

/** 🧭️ The way back to the start page and across to the other editors; it also keeps the page's title, description and
 * language in the reader's language. The only editor of a site has nowhere else to go and shows no links. */
export function ShellSiteNavigation({ navigation }: Readonly<{ navigation: ShellSiteNavigationV1 }>): React.ReactElement | null {
  const { i18n } = useUiTranslation();
  const locale = detectShellLocale(i18n.language);
  const current = navigation.editors.find((editor) => editor.current);
  React.useEffect(() => {
    if (!locale) return;
    document.documentElement.lang = locale;
    if (!current) return;
    if (!document.documentElement.hasAttribute(DOCUMENT_TITLED_ATTRIBUTE_V1)) document.title = navigation.editors.length === 1 ? navigation.title[locale] : `${current.name[locale]} – ${navigation.title[locale]}`;
    document.querySelector('meta[name="description"]')?.setAttribute("content", current.purpose[locale]);
  }, [locale, current, navigation]);
  if (!locale || navigation.editors.length === 1) return null;
  const label = navigation.label[locale];
  return (
    <nav aria-label={navigation.title[locale]} data-slot="site-navigation" className="flex h-full items-center gap-single">
      <a {...sharedBorderlessBoxProps} href={navigation.home.href} aria-label={navigation.home.name[locale]} title={navigation.home.name[locale]} className="inline-flex size-workbench items-center justify-center">
        <Icon icon="home" size="small" />
      </a>
      <Popover>
        <PopoverTrigger {...sharedBorderlessBoxProps} aria-label={label} title={label} className="inline-flex size-workbench items-center justify-center">
          <Icon icon="layout-grid" size="small" />
        </PopoverTrigger>
        <PopoverContent side="bottom" align="end" aria-label={label} className="max-w-[90vw] p-0">
          <ul className="flex flex-col py-single">
            {navigation.editors.map((editor) => (
              <li key={editor.href}>
                <a href={editor.href} aria-current={editor.current ? "page" : undefined} className="block px-double py-single underline-offset-4 hover:underline aria-[current=page]:font-bold">
                  {editor.name[locale]}
                </a>
              </li>
            ))}
          </ul>
        </PopoverContent>
      </Popover>
    </nav>
  );
}

/** 🧭️ The navbar item a shell with a site shows last. */
export function shellSiteNavigationItem(navigation: ShellSiteNavigationV1): NavbarItem {
  return { key: "siteNavigation", content: <ShellSiteNavigation navigation={navigation} /> };
}
