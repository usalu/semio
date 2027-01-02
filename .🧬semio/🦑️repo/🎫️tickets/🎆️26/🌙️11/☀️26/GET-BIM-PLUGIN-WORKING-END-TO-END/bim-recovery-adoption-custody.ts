export type RecoveryAdoptionDispositionV1 = "stale" | "deferred";
export type RecoveryRetirementPollV1 = "pending" | "retired" | "failed";
export type RecoveryCreatedInstanceV1 = Readonly<{handle:object;instanceId:number}>;
export type RecoveryRetirementHandleV1 = Readonly<{created:RecoveryCreatedInstanceV1;poll:()=>Promise<RecoveryRetirementPollV1>}>;
export type RecoveryPortAdoptionResultV1 = Readonly<{kind:"adopted"}> | Readonly<{kind:RecoveryAdoptionDispositionV1;retirement:RecoveryRetirementHandleV1}>;
export type RecoveryCustodyStatusV1<D> = Readonly<{kind:"retiring"|"cleanup-failed"|RecoveryAdoptionDispositionV1;documents:readonly D[]}> | Readonly<{kind:"released"}>;
/** 🪪 Retains one refused instance and its document custody until the exact retirement handle terminates. */
export class RecoveryAdoptionCustodyV1<D> {
  private documents:readonly D[]|null;
  private phase:"retiring"|"cleanup-failed"|RecoveryAdoptionDispositionV1="retiring";
  private pending:Promise<RecoveryCustodyStatusV1<D>>|null=null;
  private readonly disposition:RecoveryAdoptionDispositionV1;
  private readonly retirement:RecoveryRetirementHandleV1;
  constructor(created:RecoveryCreatedInstanceV1,documents:readonly D[],result:Exclude<RecoveryPortAdoptionResultV1,{kind:"adopted"}>) {
    if (result.retirement.created!==created || (result.kind!=="stale" && result.kind!=="deferred")) throw Error("recovery-retirement-owner-mismatch");
    this.documents=documents;this.disposition=result.kind;this.retirement=result.retirement;
  }
  status():RecoveryCustodyStatusV1<D> { return this.documents===null ? {kind:"released"} : {kind:this.phase,documents:this.documents}; }
  poll():Promise<RecoveryCustodyStatusV1<D>> {
    if (this.pending) return this.pending;
    if (this.documents===null || this.phase!=="retiring") return Promise.resolve(this.status());
    const pending=Promise.resolve().then(()=>this.retirement.poll()).then(result=>{if(result==="retired")this.phase=this.disposition;else if(result!=="pending")this.phase="cleanup-failed";return this.status()},()=>{this.phase="cleanup-failed";return this.status()});
    this.pending=pending;void pending.then(()=>{if(this.pending===pending)this.pending=null});return pending;
  }
  takeDocuments():readonly D[]|null {
    if (this.phase!==this.disposition || this.documents===null) return null;
    const documents=this.documents;this.documents=null;return documents;
  }
}
