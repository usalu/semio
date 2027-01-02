/** 🪪️ Observes already decoded worker results without sending a command or creating a receipt. */
export type PickerObservationScope = Readonly<{ clientInstanceId: string; spaceId: string; documentId: string; surfaceId: string; activationGeneration: string; instanceId: number; appId: string; windowKindId: string; windowId: string; actionId: string }>;
type Action = Readonly<{kind:string;clientInstanceId:string;scope:{spaceId:string;documentId:string};verifiedSurfaceId:string;activationGeneration:string;instanceId:number;actionSequence:number;outcome:string;pickerCustody?:readonly any[];originalMediaReceipt?:any}>;
export class PickerSignedObservation {
  private source: object | number | undefined;
  private operationId: string | undefined;
  private originSequence = 0;
  constructor(private readonly scope: PickerObservationScope, private readonly verify: (action: Action) => void) {}
  accept(source: object | number, action: Action): Readonly<{kind: "custody" | "published"; value: unknown}> | undefined {
    const s = this.scope;
    if (action.kind !== "browser-actor-action-result" || action.outcome !== "guest-applied" || action.clientInstanceId !== s.clientInstanceId || action.scope.spaceId !== s.spaceId || action.scope.documentId !== s.documentId || action.verifiedSurfaceId !== s.surfaceId || action.activationGeneration !== s.activationGeneration || action.instanceId !== s.instanceId) return;
    if (action.pickerCustody !== undefined) {
      if (this.source !== undefined || action.pickerCustody.length !== 1) return;
      const entry = action.pickerCustody[0], origin = entry.origin;
      if (!entry.publishedAvailable || origin.activationGeneration !== s.activationGeneration || origin.instanceId !== s.instanceId || origin.documentId !== s.documentId || origin.surfaceId !== s.surfaceId || origin.appId !== s.appId || origin.windowKindId !== s.windowKindId || origin.windowId !== s.windowId || origin.actionId !== s.actionId || origin.actionSequence > action.actionSequence) return;
      this.verify(action);
      this.source = source; this.operationId = entry.issued.loan.operationId; this.originSequence = origin.actionSequence;
      return { kind: "custody", value: { operationId: this.operationId, originSequence: this.originSequence } };
    }
    const receipt = action.originalMediaReceipt;
    if (this.source !== source || this.operationId === undefined || action.actionSequence <= this.originSequence || receipt?.operationId !== this.operationId || receipt.phase !== "complete" || receipt.result !== "accepted" || receipt.published === undefined) return;
    this.source = undefined; this.operationId = undefined;
    return { kind: "published", value: receipt.published };
  }
}

/** 📦️ Installs a bounded passive capture before the app creates its workers. */
export function installPickerWorkerCapture(): void {
  const target = window as any;
  const NativeWorker = target.Worker;
  const queue: {source:number;wire:number[]}[] = [];
  let next = 0, overflow = false;
  target.__semioPickerWire = { drain: () => { const records = queue.splice(0); const lost = overflow; overflow = false; return { records, overflow: lost }; } };
  target.Worker = new Proxy(NativeWorker, { construct(base, args, receiver) {
    const worker = Reflect.construct(base, args, receiver) as Worker, source = ++next;
    worker.addEventListener("message", event => {
      const wire = event.data?.wire;
      if (!(wire instanceof Uint8Array)) return;
      if (wire.byteLength > 524288 || queue.length >= 16) { overflow = true; return; }
      queue.push({source,wire:Array.from(wire)});
    });
    return worker;
  }});
}
