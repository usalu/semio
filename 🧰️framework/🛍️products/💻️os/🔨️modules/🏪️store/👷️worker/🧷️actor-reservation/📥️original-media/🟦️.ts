/** 🎟️ One loan issued by the live signed guest; cancellation remains pending until its guest receipt. */
export type SignedOriginalMediaLoan = Readonly<{ kind: number; maximumFileBytes: number; loan: Readonly<{ operationId: string; generation: string; instanceId: 0; documentId: string; baseRevision: string }> }>;
type Owner = Readonly<{ issued: SignedOriginalMediaLoan; actionSequence: number; child: object; bindingGeneration: bigint; state: "issued" | "open" | "cancelling" }>;
const record = (value: unknown): Record<string, unknown> | null => value !== null && typeof value === "object" && !Array.isArray(value) ? value as Record<string, unknown> : null;
const exact = (value: Record<string, unknown>, keys: readonly string[]) => Object.keys(value).length === keys.length && keys.every(key => Object.hasOwn(value, key));
const hex = (value: unknown, length: number): value is string => typeof value === "string" && value.length === length && /^[0-9a-f]+$/u.test(value);
/** 🪪️ Validates the actual guest-issued transport without substituting a Shell instance or document. */
export function parseSignedOriginalMediaLoan(value: unknown, documentId: string): SignedOriginalMediaLoan {
  const request = record(value); const loan = record(request?.loan);
  if (!request || !loan || !exact(request, ["kind", "maximumFileBytes", "loan"]) || !exact(loan, ["operationId", "generation", "instanceId", "documentId", "baseRevision"]) || !Number.isInteger(request.kind) || Number(request.kind) < 1 || Number(request.kind) > 255 || !Number.isInteger(request.maximumFileBytes) || Number(request.maximumFileBytes) < 1 || Number(request.maximumFileBytes) > 536870912 || !hex(loan.operationId, 16) || !hex(loan.generation, 16) || loan.instanceId !== 0 || loan.documentId !== documentId || !documentId || [...documentId].length > 256 || !hex(loan.baseRevision, 64)) throw new Error("signed-original-media.invalid-loan");
  return Object.freeze({ kind: Number(request.kind), maximumFileBytes: Number(request.maximumFileBytes), loan: Object.freeze({ operationId: loan.operationId, generation: loan.generation, instanceId: 0, documentId, baseRevision: loan.baseRevision }) });
}
const sameLoan = (a: SignedOriginalMediaLoan, b: SignedOriginalMediaLoan) => a.kind === b.kind && a.maximumFileBytes === b.maximumFileBytes && a.loan.operationId === b.loan.operationId && a.loan.generation === b.loan.generation && a.loan.instanceId === b.loan.instanceId && a.loan.documentId === b.loan.documentId && a.loan.baseRevision === b.loan.baseRevision;
/** 🔐️ The actor session owns registration; the Shell can only open its exact issued loan once. */
export class SignedOriginalMediaOwner {
  private current: Owner | null = null;
  private readonly documentId: string;private readonly active: () => { child: object | null; bindingGeneration: bigint; closed: boolean };
  constructor(documentId: string, active: () => { child: object | null; bindingGeneration: bigint; closed: boolean }) {this.documentId=documentId;this.active=active;}
  register(value: unknown, actionSequence: number): void {
    const issued = parseSignedOriginalMediaLoan(value, this.documentId); const state = this.active();
    if (state.closed || !state.child || this.current || !Number.isSafeInteger(actionSequence) || actionSequence < 1) throw new Error("signed-original-media.owner-unavailable");
    this.current = { issued, actionSequence, child: state.child, bindingGeneration: state.bindingGeneration, state: "issued" };
  }
  private requireCurrent(value: unknown): Owner {
    const issued = parseSignedOriginalMediaLoan(value, this.documentId); const owner = this.current; const state = this.active();
    if (!owner || state.closed || state.child !== owner.child || state.bindingGeneration !== owner.bindingGeneration || !sameLoan(issued, owner.issued)) throw new Error("signed-original-media.stale-owner");
    return owner;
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
