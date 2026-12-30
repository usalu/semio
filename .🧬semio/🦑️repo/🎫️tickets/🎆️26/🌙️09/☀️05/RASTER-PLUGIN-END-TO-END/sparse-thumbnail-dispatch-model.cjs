/** 🧭️ Executable one-slot policy model; the mounted owner must supply real scope authority and paid closure. */
class Gate {
  constructor() { this.current = undefined; this.pending = undefined; this.active = undefined; this.next = 1; }
  visit(scope) {
    this.current = scope;
    if (this.active && this.active.scope !== scope) { this.active.valid = false; this.active.phase = "closing"; }
    if (!this.active || this.active.scope !== scope || !this.active.valid) this.pending = scope;
    return "placeholder";
  }
  effect(scope) {
    if (this.active || this.current !== scope || this.pending !== scope || !Number.isSafeInteger(this.next)) return undefined;
    const ticket = this.next++;
    this.active = { ticket, scope, phase: "dispatched", valid: true, complete: false };
    this.pending = undefined;
    return ticket;
  }
  admit(ticket, scope) {
    const a = this.active;
    if (!a || a.ticket !== ticket || a.scope !== scope || this.current !== scope || a.phase !== "dispatched") return "refuse";
    a.phase = "running";
    return "started";
  }
  complete(ticket, scope) {
    const a = this.active;
    if (!a || a.ticket !== ticket || a.scope !== scope || this.current !== scope || a.phase !== "running") return "refuse";
    a.complete = true; a.phase = "closing";
    return "closing";
  }
  cancel(ticket) {
    const a = this.active;
    if (!a || a.ticket !== ticket) return "refuse";
    a.valid = false; a.phase = "closing";
    return "closing";
  }
  retire(ticket, scope, paid) {
    const a = this.active;
    if (!a || a.ticket !== ticket || a.scope !== scope || a.phase !== "closing") return "none";
    if (!paid) return "waiting";
    const refresh = a.valid && a.complete && this.current === a.scope;
    this.active = undefined;
    return refresh ? "refresh" : "none";
  }
}
module.exports = { Gate };
