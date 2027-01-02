type PublishedGate<S extends object> = Readonly<{capturePublished(session:S):(()=>boolean)|null}>;
type RetirementReceipt = Readonly<{current():boolean}>;
type Owner<S extends object,H extends object> = Readonly<{session:S;handle:H}>;
type Ticket = object;
type Captured = Readonly<{epoch:object;receipt:RetirementReceipt;gateCurrent:()=>boolean}>;
/** 🪪 Serializes one gate-bound primary owner against an exact retirement admission. */
export class PrimaryOwnerCasV1<S extends object,H extends object> {
  private session:S;private handle:H;private epoch:object={};
  private state:"live"|"checking"|"uncertain"="live";
  private readonly tickets=new WeakMap<Ticket,Captured>();
  constructor(private readonly gate:PublishedGate<S>,session:S,handle:H){this.session=session;this.handle=handle}
  capture(session:S,handle:H,receipt:RetirementReceipt):Ticket|null {
    if(this.state!=="live" || session!==this.session || handle!==this.handle)return null;
    const epoch=this.epoch;
    try {const gateCurrent=this.gate.capturePublished(session);if(!gateCurrent || !gateCurrent() || !receipt.current() || this.state!=="live" || this.epoch!==epoch || this.session!==session || this.handle!==handle)return null;const token=Object.freeze({});this.tickets.set(token,{epoch,receipt,gateCurrent});return token}catch{return null}
  }
  swap(token:Ticket|null,next:Owner<S,H>,receipt:RetirementReceipt,publish:(session:S)=>void):"committed"|"stale"|"uncertain" {
    if(this.state!=="live" || !token || !next || !next.session || typeof next.session!=="object" || !next.handle || typeof next.handle!=="object")return "stale";
    const captured=this.tickets.get(token);if(!captured || captured.epoch!==this.epoch || captured.receipt!==receipt)return "stale";
    this.state="checking";
    try {if(!captured.gateCurrent() || !receipt.current()){this.state="live";return "stale"}}catch{this.state="live";return "stale"}
    try {
      const returned=publish(next.session) as unknown;
      if(returned!==undefined){if(returned && typeof (returned as PromiseLike<unknown>).then==="function")void Promise.resolve(returned).catch(()=>{});this.state="uncertain";return "uncertain"}
      this.session=next.session;this.handle=next.handle;this.epoch={};this.state="live";return "committed";
    } catch {this.state="uncertain";return "uncertain"}
  }
}
