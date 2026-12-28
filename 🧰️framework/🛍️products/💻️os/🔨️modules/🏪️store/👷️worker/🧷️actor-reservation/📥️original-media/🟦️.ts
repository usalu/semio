import { parseSignedOriginalMediaLoan, type SignedOriginalMediaLoan } from "@semio-tech/framework/browser-bundle/action-handoff";
export { parseSignedOriginalMediaLoan };
export type { SignedOriginalMediaLoan };
type Owner = Readonly<{ issued: SignedOriginalMediaLoan; actionSequence: number; child: object; bindingGeneration: bigint; state: "issued" | "open" | "cancelling" }>;
const sameLoan = (a: SignedOriginalMediaLoan, b: SignedOriginalMediaLoan) => a.kind === b.kind && a.maximumFileBytes === b.maximumFileBytes && a.loan.operationId === b.loan.operationId && a.loan.generation === b.loan.generation && a.loan.instanceId === b.loan.instanceId && a.loan.documentId === b.loan.documentId && a.loan.baseRevision === b.loan.baseRevision && a.source?.kind === b.source?.kind && a.source?.publicationRevision === b.source?.publicationRevision && a.source?.destinationDigest === b.source?.destinationDigest;
/** 🔐️ The actor session owns registration; the Shell can only open its exact issued loan once. */
export class SignedOriginalMediaOwner {
  private current: Owner | null = null;
  private readonly issuedLoans = new WeakMap<object, Set<string>>();
  private readonly documentId: string;
  private readonly active: () => { child: object | null; bindingGeneration: bigint; closed: boolean };
  constructor(documentId: string, active: () => { child: object | null; bindingGeneration: bigint; closed: boolean }) {this.documentId=documentId;this.active=active;}
  register(value: unknown, actionSequence: number): void {
    const issued = parseSignedOriginalMediaLoan(value, this.documentId); const state = this.active();
    if (state.closed || !state.child || this.current || !Number.isSafeInteger(actionSequence) || actionSequence < 1) throw new Error("signed-original-media.owner-unavailable");
    const loans = this.issuedLoans.get(state.child) ?? new Set<string>();
    const key = [state.bindingGeneration, issued.loan.instanceId, issued.loan.operationId, issued.loan.generation].join("/");
    if (loans.has(key)) throw new Error("signed-original-media.loan-reused");
    loans.add(key);
    this.issuedLoans.set(state.child, loans);
    this.current = { issued, actionSequence, child: state.child, bindingGeneration: state.bindingGeneration, state: "issued" };
  }
  private requireCurrent(value: unknown): Owner {
    const issued = parseSignedOriginalMediaLoan(value, this.documentId); const owner = this.current; const state = this.active();
    if (!owner || state.closed || state.child !== owner.child || state.bindingGeneration !== owner.bindingGeneration || !sameLoan(issued, owner.issued)) throw new Error("signed-original-media.stale-owner");
    return owner;
  }
  verify(value: unknown): Readonly<{ issued: SignedOriginalMediaLoan; actionSequence: number }> {
    const owner = this.requireCurrent(value);
    return { issued: owner.issued, actionSequence: owner.actionSequence };
  }
  open(value: unknown): Readonly<{ issued: SignedOriginalMediaLoan; actionSequence: number }> {
    const owner = this.requireCurrent(value); if (owner.state !== "issued") throw new Error("signed-original-media.already-open");
    this.current = { ...owner, state: "open" }; return { issued: owner.issued, actionSequence: owner.actionSequence };
  }
  cancel(value: unknown): Readonly<{ issued: SignedOriginalMediaLoan; actionSequence: number }> {
    const owner = this.requireCurrent(value); this.current = { ...owner, state: "cancelling" };
    return { issued: owner.issued, actionSequence: owner.actionSequence };
  }
  retire(): void { this.current = null; }
}
