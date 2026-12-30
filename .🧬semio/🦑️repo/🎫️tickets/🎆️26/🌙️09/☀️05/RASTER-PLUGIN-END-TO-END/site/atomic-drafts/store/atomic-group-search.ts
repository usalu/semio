/** 🧪️ Unmounted model: a provisional ordered identity search, never an authority or receipt. */
type Scope = Readonly<{ issuance: string; authority: string; revision: string; inspection: string; instance: string; generation: string; document: string; schema: string }>;
type Candidate = Readonly<{ key: string; authoredId: string; rows: readonly string[] }>;
type Result = "pending" | "unavailable" | "provisional";
type Phase = "scan" | "rows" | "retire" | "done";
const fields: readonly (keyof Scope)[] = ["issuance", "authority", "revision", "inspection", "instance", "generation", "document", "schema"];
const validId = (id: string) => typeof id === "string" && id.length > 0 && new TextEncoder().encode(id).length <= 128;

/** 🔎️ Each call borrows at most one candidate or one ordered row. */
export class GroupSearch {
  phase: Phase = "scan";
  private result: Result = "pending";
  private readonly scope: Scope;
  private index = 0;
  private row = 0;
  private candidate?: Candidate;
  private readonly seen = new Set<string>();
  constructor(scope: Scope, private readonly authoredId: string, private readonly original: readonly string[], private readonly candidates: readonly Candidate[]) {
    this.scope = { ...scope };
    if (!fields.every(key => validId(scope[key])) || !validId(authoredId) || !Object.isFrozen(original) || !Object.isFrozen(candidates) || original.length < 1 || original.length > 4096 || candidates.length > 4096) this.fail();
  }
  private fail(): Result { this.phase = "done"; return this.result = "unavailable"; }
  step(scope: Scope, original: readonly string[], candidates: readonly Candidate[], cancelled: boolean): Result {
    if (cancelled || original !== this.original || candidates !== this.candidates || !fields.every(key => scope[key] === this.scope[key])) return this.fail();
    if (this.phase === "done") return this.result;
    if (this.phase === "scan") {
      if (this.index === candidates.length) {
        if (!this.candidate || this.candidate.rows.length !== original.length) return this.fail();
        this.phase = "rows";
        return "pending";
      }
      const next = candidates[this.index++]!;
      if (!Object.isFrozen(next) || !Object.isFrozen(next.rows) || !validId(next.key) || !validId(next.authoredId) || next.rows.length > 4096) return this.fail();
      if (next.authoredId === this.authoredId) {
        if (this.candidate) return this.fail();
        this.candidate = next;
      }
      return "pending";
    }
    if (this.phase === "rows") {
      if (this.row === original.length) { this.phase = "retire"; return "pending"; }
      const id = original[this.row]!;
      const other = this.candidate!.rows[this.row++]!;
      if (!validId(id) || !validId(other) || this.seen.has(id) || id !== other) return this.fail();
      this.seen.add(id);
      return "pending";
    }
    this.phase = "done";
    return this.result = "provisional";
  }
}
