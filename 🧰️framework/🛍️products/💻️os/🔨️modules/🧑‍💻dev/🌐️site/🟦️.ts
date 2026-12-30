/** 🌐️ Static playground site: which editor a page of a multi-editor build boots, and where a reader can go from there. */

export const SITE_ELEMENT_ID = "semio-site";
export type SiteTextsV1 = Readonly<{ en: string; de: string }>;
export type SiteEditorV1 = Readonly<{ variant: string; name: SiteTextsV1; purpose: SiteTextsV1; example?: string; documentExample?: string }>;
export type SiteRecoveryV1 = Readonly<{ title: SiteTextsV1; message: SiteTextsV1; reload: SiteTextsV1; back: SiteTextsV1 }>;
export type EmbeddedSiteV1 = Readonly<{ version: 1; current: string; title: SiteTextsV1; home: SiteTextsV1; switcher: SiteTextsV1; recovery: SiteRecoveryV1; editors: readonly SiteEditorV1[] }>;
export type SitePlaygroundRowV1 = Readonly<{ variant: string; pluginId: string; aliases?: readonly string[] }>;

/** 🏠️ Where an editor lives: a site with one editor is that editor, so its address is the root. */
export function siteEditorAddressV1(editors: readonly unknown[], variant: string): string {
  return editors.length === 1 ? "/" : `/${variant}/`;
}

/** 📚️ The example an editor page opens a new document with: the one its picture shows. */
export function siteExampleV1(site: EmbeddedSiteV1 | undefined): string | undefined {
  return site?.editors.find((editor) => editor.variant === site.current)?.example;
}

/** 📄️ The example an editor's first document already is: the picker names it without loading it again. */
export function siteDocumentExampleV1(site: EmbeddedSiteV1 | undefined): string | undefined {
  return site?.editors.find((editor) => editor.variant === site.current)?.documentExample;
}

/** 📖️ Reads the declaration the site publication wrote into an editor page; absent on a development serve. */
export function readEmbeddedSiteV1(source: Pick<Document, "getElementById">): EmbeddedSiteV1 | undefined {
  const text = source.getElementById(SITE_ELEMENT_ID)?.textContent;
  if (!text) return undefined;
  const site = JSON.parse(text) as EmbeddedSiteV1;
  if (site.version !== 1 || !site.editors.some((editor) => editor.variant === site.current)) throw new Error("Invalid embedded site declaration");
  return site;
}

/** 🎯️ The variant to boot: the editor page's own, else a `?plugin=` naming a sibling of the built variant, else the built one.
 * Only playgrounds of the plugin the build was made for are reachable. */
export function selectPlaygroundVariantV1(input: Readonly<{ built: string; playgrounds: readonly SitePlaygroundRowV1[]; search: string; site?: EmbeddedSiteV1 }>): string {
  const { built, playgrounds, search, site } = input;
  const row = (name: string) => playgrounds.find((entry) => entry.variant === name || entry.aliases?.includes(name));
  const owner = row(built)?.pluginId;
  const requested = site?.current ?? new URLSearchParams(search).get("plugin");
  if (!requested || owner === undefined) return built;
  const target = row(requested);
  if (target?.pluginId === owner) return target.variant;
  if (site) throw new Error(`Site editor ${requested} is not a playground of the built plugin ${owner}`);
  return built;
}

/** 🧭️ The links an editor page offers: the start page and every editor of the site. */
export function siteNavigationV1(site: EmbeddedSiteV1) {
  return {
    title: site.title,
    label: site.switcher,
    home: { href: "/", name: site.home },
    recovery: site.recovery,
    editors: site.editors.map((editor) => ({ href: siteEditorAddressV1(site.editors, editor.variant), name: editor.name, purpose: editor.purpose, current: editor.variant === site.current })),
  };
}
