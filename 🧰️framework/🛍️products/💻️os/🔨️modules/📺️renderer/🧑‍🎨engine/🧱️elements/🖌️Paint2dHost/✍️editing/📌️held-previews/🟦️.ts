/** 📌️ Which finished paint previews stay over a surface: one per press, dropped only when the surface shows an image that
 * contains it, or the guest says it never lands.
 *
 * @see the stroke correlation contract of the raster guest's press ledger (`✏️editor/🧾️press-ledger`).
 */

export type PressLedger = Readonly<{ applied?: readonly string[]; refused?: readonly string[]; withdrawn?: readonly string[]; failed?: readonly string[]; oldest?: string }>;

/** 🖼️ What one publication says about the picture of a layer or mask: the key of the pixels it names and the key of the
 * pixels the surface shows, `undefined` while the named ones are still coming. */
export type LayerPicture = Readonly<{ named: string; shown: string | undefined }>;

export type PressPublication = Readonly<{ presses?: Readonly<Record<string, PressLedger>>; picture: (layerId: string, target: "pixels" | "mask") => LayerPicture | undefined }>;

export type HeldPreview = { readonly press: string; readonly layerId: string; readonly target: "pixels" | "mask"; readonly order: number; readonly seen: string; contained: boolean };

const REMEMBERED = 2048;

/** 🗂️ The held previews of one surface in the order dispatched. Until a publication carries `presses`, a preview goes as
 * soon as its layer shows other pixels than at its press. */
export class HeldPreviews {
  private list: HeldPreview[] = [];
  private readonly orders = new Map<string, number>();
  private readonly covers = new Map<string, Set<string>>();
  private order = 0;
  private listed = false;
  private session?: string;

  get entries(): readonly HeldPreview[] {
    return this.list;
  }

  /** 🧾️ Whether a guest ever published `presses`; from then on only its word and its images drop a preview. */
  get correlated(): boolean {
    return this.listed;
  }

  add(press: string, layerId: string, target: "pixels" | "mask", seen: string): void {
    this.order += 1;
    this.orders.set(press, this.order);
    if (this.orders.size > REMEMBERED) this.orders.delete(this.orders.keys().next().value!);
    this.list.push({ press, layerId, target, order: this.order, seen, contained: false });
  }

  remove(press: string): readonly HeldPreview[] {
    const gone = this.list.filter((held) => held.press === press);
    this.list = this.list.filter((held) => held.press !== press);
    return gone;
  }

  /** 🔄️ Notes the guest session of a publication. Another one than before ends every preview, and those not known to be in
   * a picture are lost. */
  restart(session: string | undefined): { gone: readonly HeldPreview[]; lost: number } {
    const changed = session !== undefined && this.session !== undefined && this.session !== session;
    this.session = session ?? this.session;
    if (!changed) return { gone: [], lost: 0 };
    const gone = this.list;
    this.list = [];
    this.covers.clear();
    return { gone, lost: gone.filter((held) => !held.contained).length };
  }

  /** 👁️ Takes one publication and returns the previews it ends. */
  observe(publication: PressPublication): readonly HeldPreview[] {
    if (publication.presses) this.listed = true;
    const gone = this.list.filter((held) => this.ends(held, publication));
    if (gone.length > 0) this.list = this.list.filter((held) => !gone.includes(held));
    return gone;
  }

  private ends(held: HeldPreview, { presses, picture }: PressPublication): boolean {
    const shownPicture = picture(held.layerId, held.target);
    if (!this.listed) return shownPicture?.shown !== undefined && shownPicture.shown !== held.seen;
    const ledger = presses?.[held.layerId];
    if (ledger?.refused?.includes(held.press) || ledger?.withdrawn?.includes(held.press)) return true;
    const oldest = ledger?.oldest === undefined ? undefined : this.orders.get(ledger.oldest);
    if (ledger?.applied?.includes(held.press) || (oldest !== undefined && held.order < oldest)) held.contained = true;
    if (held.contained && shownPicture) {
      const covered = this.covers.get(shownPicture.named) ?? new Set<string>();
      this.covers.set(shownPicture.named, covered.add(held.press));
      if (this.covers.size > REMEMBERED) this.covers.delete(this.covers.keys().next().value!);
    }
    if (!shownPicture) return held.contained;
    return shownPicture.shown !== undefined && ((held.contained && shownPicture.shown === shownPicture.named) || (this.covers.get(shownPicture.shown)?.has(held.press) ?? false));
  }
}
