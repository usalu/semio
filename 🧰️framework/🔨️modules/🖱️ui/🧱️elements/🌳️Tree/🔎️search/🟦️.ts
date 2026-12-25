/** 🔎️ Filtering of tree data: matching rows stay with their ancestors, a matching container keeps its rows, and every
 * kept container is opened. A tree that materialises only a window of its rows cannot be filtered here — its host does. */
import type { ReactNode } from "react";
import type { TreeDataItem, TreeDataSection } from "../📋️data/🟦️.ts";

/** 🔢️ The row count from which a tree offers its own search box. */
export const TREE_SEARCH_MIN_ROWS = 12;

export interface TreeSearchResult {
  readonly sections: readonly TreeDataSection[];
  readonly hits: number;
  readonly openItemIds: readonly string[];
  readonly openSectionIds: readonly string[];
}

export function treeSearchText(value: string): string {
  return value.normalize("NFD").replace(/\p{M}/gu, "").toLowerCase().trim();
}

/** 🔤️ The words a rendered label shows: its text, and that of the elements nested in it. */
function nodeText(node: ReactNode): string {
  if (typeof node === "string" || typeof node === "number") return String(node);
  if (Array.isArray(node)) return node.map(nodeText).join(" ");
  return typeof node === "object" && node !== null && "props" in node ? nodeText((node.props as { readonly children?: ReactNode }).children) : "";
}

function rowText(row: TreeDataItem): string {
  return treeSearchText([nodeText(row.label), row.ariaLabel ?? "", nodeText(row.description), row.keywords ?? ""].join(" "));
}

export function treeRowCount(sections: readonly TreeDataSection[]): number {
  const count = (items: readonly TreeDataItem[]): number => items.reduce((total, item) => total + 1 + count(item.items ?? []), 0);
  return sections.reduce((total, section) => total + count(section.items ?? []), 0);
}

export function treeIsWindowed(sections: readonly TreeDataSection[]): boolean {
  const partial = (total: number | undefined, offset: number | undefined, items: readonly TreeDataItem[]): boolean => (total !== undefined && ((offset ?? 0) > 0 || total > items.length)) || items.some((item) => partial(item.window?.total, item.window?.offset, item.items ?? []));
  return sections.some((section) => partial(section.window?.total, section.window?.offset, section.items ?? []));
}

export function searchTree(sections: readonly TreeDataSection[], query: string): TreeSearchResult {
  const needle = treeSearchText(query);
  const openItemIds: string[] = [];
  const openSectionIds: string[] = [];
  let hits = 0;
  const countHits = (items: readonly TreeDataItem[]): void => {
    for (const item of items) {
      if (rowText(item).includes(needle)) hits += 1;
      countHits(item.items ?? []);
    }
  };
  const visit = (items: readonly TreeDataItem[]): TreeDataItem[] =>
    items.flatMap((item) => {
      if (rowText(item).includes(needle)) {
        countHits([item]);
        return [item];
      }
      const kept = visit(item.items ?? []);
      if (kept.length === 0) return [];
      openItemIds.push(item.id);
      return [{ ...item, items: kept, window: undefined }];
    });
  if (needle === "") return { sections, hits, openItemIds, openSectionIds };
  const filtered = sections.flatMap((section) => {
    const kept = visit(section.items ?? []);
    if (kept.length === 0) return [];
    openSectionIds.push(section.id);
    return [{ ...section, items: kept, window: undefined }];
  });
  return { sections: filtered, hits, openItemIds, openSectionIds };
}
