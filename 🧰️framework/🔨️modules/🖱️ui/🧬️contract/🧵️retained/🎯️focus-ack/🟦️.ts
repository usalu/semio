export type FocusAddress = Readonly<{
  activation: string;
  instance: number;
  guestLifetime: string;
  surface: string;
  window: string | null;
  viewSequence: string;
}>;

export type FocusResolution = Readonly<{
  address: FocusAddress;
  treeRevision: string;
  disposition: "changed" | "unchanged";
}>;

const sameAddress = (a: FocusAddress, b: FocusAddress) =>
  a.activation === b.activation && a.instance === b.instance && a.guestLifetime === b.guestLifetime &&
  a.surface === b.surface && a.window === b.window && a.viewSequence === b.viewSequence;
const ownerKey = (a: FocusAddress) => `${a.activation}/${a.instance}/${a.guestLifetime}`;
const scopeKey = (a: FocusAddress) => JSON.stringify([a.activation, a.instance, a.guestLifetime, a.surface]);
const copyResolution = (r: FocusResolution): FocusResolution => ({ ...r, address: { ...r.address } });

export class RetainedPanelFocusGate {
  private current: FocusAddress | null = null;
  private requested = false;
  private failed = false;
  private receipt: FocusResolution | null = null;
  private installed: FocusResolution | null = null;
  private readonly retired = new Set<string>();
  private readonly sequences = new Map<string, bigint>();

  focus(address: FocusAddress): void {
    if (this.retired.has(ownerKey(address))) return;
    const scope = scopeKey(address);
    const sequence = BigInt(address.viewSequence);
    const prior = this.sequences.get(scope);
    if (prior !== undefined && sequence <= prior) return;
    this.sequences.set(scope, sequence);
    this.current = { ...address };
    this.requested = false;
    this.failed = false;
    this.receipt = null;
    this.installed = null;
  }

  retire(address: FocusAddress): void {
    this.retired.add(ownerKey(address));
    if (this.current && ownerKey(this.current) === ownerKey(address)) {
      this.current = null;
      this.requested = false;
      this.receipt = null;
      this.installed = null;
    }
  }

  request(address: FocusAddress): void {
    if (this.current && sameAddress(this.current, address) && !this.failed) this.requested = true;
  }

  cancel(address: FocusAddress): void {
    if (this.current && sameAddress(this.current, address)) {
      this.failed = true;
      this.receipt = null;
      this.installed = null;
    }
  }

  resolve(resolution: FocusResolution): void {
    if (this.requested && !this.failed && this.current && sameAddress(this.current, resolution.address)) this.receipt = copyResolution(resolution);
  }

  install(resolution: FocusResolution): void {
    if (this.requested && !this.failed && this.current && sameAddress(this.current, resolution.address)) this.installed = copyResolution(resolution);
  }

  permits(address: FocusAddress, treeRevision: string): boolean {
    const receipt = this.receipt;
    const installed = this.installed;
    return !!this.current && this.current.window !== null && this.requested && !this.failed && sameAddress(this.current, address) &&
      !!receipt && !!installed && sameAddress(receipt.address, installed.address) && receipt.treeRevision === installed.treeRevision &&
      receipt.disposition === installed.disposition && receipt.treeRevision === treeRevision;
  }
}
