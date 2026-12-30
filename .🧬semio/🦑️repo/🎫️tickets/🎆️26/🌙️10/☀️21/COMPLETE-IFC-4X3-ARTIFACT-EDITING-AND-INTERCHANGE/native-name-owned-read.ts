/** 🧷 Pins the existing owned-view and node-read identities for one presentation lifetime. */
export class NameOwnedRead {
  #retired = false;
  constructor(
    private readonly surface: { readonly view: { readonly revision: number } },
    private readonly subscription: { readonly snapshot: { readonly version: number } | null },
    private readonly snapshot: { readonly version: number },
    private readonly view: { readonly revision: number },
  ) {}
  current(): boolean {
    if (this.#retired) return false;
    try { return this.surface.view === this.view && this.subscription.snapshot === this.snapshot && this.snapshot.version === this.view.revision; }
    catch { return false; }
  }
  retire(): void { this.#retired = true; }
}
