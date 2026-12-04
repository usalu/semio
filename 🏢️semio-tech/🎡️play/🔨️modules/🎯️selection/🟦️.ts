import rulesFile from "./🔣️.json" with { type: "json" };

export type PlaySelectionRulesV1 = typeof rulesFile;
export type PlaySelectionGraphV1 = { readonly panes: readonly { readonly variant: string; readonly components: readonly string[] }[]; readonly components: readonly { readonly id: string; readonly ownerRoot: string }[] };
export type PlaySelectionV1 = { readonly kind: "none" | "scoped" | "full"; readonly variants: readonly string[]; readonly scope: string | null };

export const PLAY_SELECTION_RULES: PlaySelectionRulesV1 = rulesFile;

/** 🎯️ Which pane variants a set of changed paths makes necessary: owner roots of components decide first (longest root, so a nested component narrows its parent), then framework and shell prefixes, anything else is full; ignored paths decide nothing. */
export function selectPlayScopeV1(changed: readonly string[], graph: PlaySelectionGraphV1, rules: PlaySelectionRulesV1 = PLAY_SELECTION_RULES): PlaySelectionV1 {
  const all = graph.panes.map(pane => pane.variant), picked = new Set<string>();
  let shell = false, full = false, any = false;
  for (const raw of changed) {
    const path = raw.replaceAll("\\", "/").replace(/^\.\//u, "");
    if (rules.ignoredPrefixes.some(prefix => path.startsWith(prefix)) || rules.ignoredSuffixes.some(suffix => path.endsWith(suffix))) continue;
    any = true;
    const roots = graph.components.filter(component => path.startsWith(component.ownerRoot)), longest = Math.max(0, ...roots.map(component => component.ownerRoot.length));
    if (roots.length) {
      const ids = new Set(roots.filter(component => component.ownerRoot.length === longest).map(component => component.id));
      for (const pane of graph.panes) if (pane.components.some(id => ids.has(id))) picked.add(pane.variant);
    } else if (rules.fullPrefixes.some(prefix => path.startsWith(prefix))) full = true;
    else if (rules.shellPrefixes.some(prefix => path.startsWith(prefix))) shell = true;
    else full = true;
  }
  if (!any) return { kind: "none", variants: [], scope: null };
  const variants = all.filter(variant => picked.has(variant));
  if (!full && !variants.length && !shell) return { kind: "none", variants: [], scope: null };
  const chosen = variants.length ? variants : [rules.shellVariant];
  if (full || chosen.length > rules.maxScopedVariants) return { kind: "full", variants: all, scope: null };
  return { kind: "scoped", variants: chosen, scope: chosen.join(",") };
}
