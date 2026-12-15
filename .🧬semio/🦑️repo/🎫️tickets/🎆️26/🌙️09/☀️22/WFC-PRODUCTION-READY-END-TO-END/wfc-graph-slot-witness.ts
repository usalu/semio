/** 🕸️ Collects public virtual Slots rows independently of the graph camera. */
export type SlotRow = { index: number; id: string; geometry: string };
export const slotWindowKey = (variant: "wfc2d" | "wfc3d") => "wfc-" + variant + "-artifact.slots";

/** 🔎️ Reads rows owned by this exact tree window and their accessible descriptions. */
export function readSlotRows(window: Element): SlotRow[] {
  return Array.from(window.querySelectorAll<HTMLElement>("[data-tree-window-row][role=treeitem]"))
    .filter(row => row.closest("[data-tree-window-key]") === window)
    .map(row => {
      const label = row.querySelector<HTMLElement>("[data-slot=tree-label]");
      const description = label?.getAttribute("aria-describedby");
      return { index: Number(row.getAttribute("data-tree-window-row")), id: label?.textContent?.trim() ?? "", geometry: description ? row.ownerDocument.getElementById(description)?.textContent?.trim() ?? "" : "" };
    });
}

/** 📐️ Validates rows and rejects conflicting indexes or identities across virtual windows. */
export class SlotWitness {
  private rows = new Map<number, SlotRow>();
  private ids = new Map<string, number>();
  constructor(private dimensions: 2 | 3, private total = 256) {}
  add(rows: readonly SlotRow[]): void {
    const number = "[-+]?(?:[0-9]+(?:\\.[0-9]+)?|\\.[0-9]+)(?:[eE][-+]?[0-9]+)?";
    const pattern = new RegExp("^\\(" + Array(this.dimensions).fill(number).join(", ") + "\\) " + Array(this.dimensions).fill(number).join(" × ") + "$");
    const batch = new Set<number>();
    for (const row of rows) {
      if (!Number.isInteger(row.index) || row.index < 0 || row.index >= this.total || !row.id || !pattern.test(row.geometry)) throw new Error("invalid slot row");
      if (batch.has(row.index)) throw new Error("duplicate slot row");
      batch.add(row.index);
      const prior = this.rows.get(row.index);
      if (prior && (prior.id !== row.id || prior.geometry !== row.geometry)) throw new Error("conflicting slot row");
      const index = this.ids.get(row.id);
      if (index !== undefined && index !== row.index) throw new Error("duplicate slot identity");
      this.rows.set(row.index, { ...row });
      this.ids.set(row.id, row.index);
    }
  }
  firstMissing(): number | null {
    for (let index = 0; index < this.total; index++) if (!this.rows.has(index)) return index;
    return null;
  }
  complete(): SlotRow[] {
    if (this.rows.size !== this.total) throw new Error("incomplete slots: " + this.rows.size + "/" + this.total);
    return [...this.rows.values()].sort((a, b) => a.index - b.index);
  }
}
