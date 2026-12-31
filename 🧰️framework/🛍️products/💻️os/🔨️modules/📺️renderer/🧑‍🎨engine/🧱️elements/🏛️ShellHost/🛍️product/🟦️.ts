/** 🛍️ What one distribution of the shell offers ({@link ./🧬️schema/🔣️.json}): the ids it leaves out, the order of its panel
 * tabs, its camera projections and which dropped files each import verb takes. Without a declaration everything is offered. */
import { createContext, useContext } from "../../⚛️react-port/🟦️.ts";

export type ShellProductImportV1 = Readonly<{ action: string; extensions: readonly string[] }>;
export type ShellProductV1 = Readonly<{ version: 1; hidden: readonly string[]; panelOrder: readonly string[]; projections: readonly string[]; imports: readonly ShellProductImportV1[]; pickers: Readonly<Record<string, string>>; singleStrip: boolean; shortcutNames?: Readonly<Record<string, Readonly<{ en: string; de: string }>>>; interruptedRunNotices?: Readonly<Record<string, Readonly<{ en: string; de: string }>>> }>;

export const WHOLE_SHELL_PRODUCT_V1: ShellProductV1 = Object.freeze({ version: 1, hidden: [], panelOrder: [], projections: [], imports: [], pickers: {}, singleStrip: false });

/** 🚦️ Whether the distribution offers the command, panel tab, setting or chrome chip of this id. */
export const productOffersV1 = (product: ShellProductV1, id: string): boolean => !product.hidden.includes(id);

/** 🎥️ Whether the distribution offers a camera projection; an empty list offers all of them. */
export const productOffersProjectionV1 = (product: ShellProductV1, id: string): boolean => product.projections.length === 0 || product.projections.includes(id);

type ProductTabV1 = Readonly<{ id: string; order?: number; children?: readonly unknown[] }>;

/** 🗂️ One strip of panel tabs as the distribution shows it: hidden tabs left out at every depth, the declared ones first. */
export function productTabsV1<Tab extends ProductTabV1>(product: ShellProductV1, tabs: readonly Tab[]): Tab[] {
  if (product.hidden.length === 0 && product.panelOrder.length === 0) return tabs as Tab[];
  const rank = (tab: Tab, index: number) => {
    const at = product.panelOrder.indexOf(tab.id);
    return at < 0 ? product.panelOrder.length + index : at;
  };
  return [...tabs]
    .sort((a, b) => (a.order ?? 0) - (b.order ?? 0))
    .map((tab, index) => ({ tab, at: rank(tab, index) }))
    .filter(({ tab }) => productOffersV1(product, tab.id))
    .sort((a, b) => a.at - b.at)
    .map(({ tab }, order) => ({ ...tab, order, ...(tab.children === undefined ? {} : { children: productTabsV1(product, tab.children as readonly Tab[]) }) }));
}

/** 🚏️ The two strips of the top band as the distribution docks them: apart, or joined at the start so that one strip
 * holds every panel and one side of the band stays with the program's own controls. */
export const productTopStripsV1 = <Tab>(product: ShellProductV1, start: readonly Tab[], end: readonly Tab[]): Readonly<{ start: Tab[]; end: Tab[] }> =>
  product.singleStrip ? { start: [...start, ...end], end: [] } : { start: [...start], end: [...end] };

/** 📥️ Which import verb takes which of the dropped files, in declared order; `rest` is what none of them takes. */
export function productImportsV1<File extends Readonly<{ name: string }>>(product: ShellProductV1, files: readonly File[]): Readonly<{ groups: readonly Readonly<{ action: string; files: File[] }>[]; rest: File[] }> {
  const extension = (file: File) => file.name.slice(file.name.lastIndexOf(".") + 1).toLowerCase();
  const groups = product.imports.map((entry) => ({ action: entry.action, files: files.filter((file) => entry.extensions.includes(extension(file))) })).filter((group) => group.files.length > 0);
  const taken = new Set(groups.flatMap((group) => group.files));
  return { groups, rest: files.filter((file) => !taken.has(file)) };
}

/** 📎️ What the file picker of an import verb offers: the distribution's narrower list, else the program's own. */
export const productAcceptV1 = (product: ShellProductV1, action: string, accept: string): string => product.pickers[action] ?? accept;

/** 🛬️ Hands dropped files to the import verbs the distribution declares, as if each verb's picker had chosen them;
 * undefined when it declares none for any of them. */
export function productDropV1<File extends Readonly<{ name: string }>>(product: ShellProductV1, files: readonly File[], ports: Readonly<{ offer: (files: File[]) => () => void; run: (action: string) => Promise<Readonly<{ kind: string }>>; open: (file: File) => Promise<unknown> }>): Promise<void> | undefined {
  const { groups, rest } = productImportsV1(product, files);
  if (groups.length === 0) return undefined;
  return (async () => {
    for (const group of groups) {
      const withdraw = ports.offer(group.files);
      if ((await ports.run(group.action)).kind === "refused") withdraw();
    }
    for (const file of rest) await ports.open(file);
  })();
}

export const ShellProductContext = createContext<ShellProductV1>(WHOLE_SHELL_PRODUCT_V1);

/** 🪝️ The distribution this shell is mounted as. */
export const useShellProduct = (): ShellProductV1 => useContext(ShellProductContext);
