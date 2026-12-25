/** 🎯️ One play build serves either the whole grid or one standalone site of the static-site roster: its host, panes, title and single-host publication. */
export type PlaySiteRosterRow = Readonly<{ host: string; title: Readonly<{ en: string }>; panes: readonly string[] }>;

type Group = Readonly<{ panes: readonly Readonly<{ variant: string }>[] }>;

/** 🎯️ Selects what a build serves. No site id keeps the catalog as authored; a site id keeps exactly its panes on its own host, which then carries every file, keeps its state across reloads and ships gzip component cores.
 * @see ../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🎛️sites/🔣️.json */
export function playSiteSelectionV1<G extends Group>(catalog: Readonly<{ host: string; groups: readonly G[] }>, sites: Readonly<Record<string, PlaySiteRosterRow>>, id: string | undefined): Readonly<{ id: string | undefined; standalone: boolean; host: string; title: string; groups: readonly G[] }> {
  if (!id) return { id: undefined, standalone: false, host: catalog.host, title: "semio · Play", groups: catalog.groups };
  const site = Object.hasOwn(sites, id) ? sites[id] : undefined;
  if (!site) throw new Error(`Unknown static site: ${id} / Unbekannte statische Seite: ${id}`);
  const groups = catalog.groups.map(group => ({ ...group, panes: group.panes.filter(pane => site.panes.includes(pane.variant)) })).filter(group => group.panes.length) as G[];
  const missing = site.panes.filter(variant => !groups.some(group => group.panes.some(pane => pane.variant === variant)));
  if (missing.length || !site.panes.length) throw new Error(`Static site ${id} names no authored pane: ${missing.join(", ")} / Statische Seite ${id} nennt keine vorhandene Ansicht: ${missing.join(", ")}`);
  return { id, standalone: true, host: site.host, title: site.title.en, groups };
}
