import { artifacts, type ArtifactState } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/👷️worker/🧾️document-state/🟦️.ts";

/** 📬️ A detached ordered ingress for one exact document incarnation. */
export class AtomicIngressOwnerV1 {
  private tail: Promise<void> = Promise.resolve();
  private readonly active = new Set<string>();
  private retired = false;
  constructor(private readonly state: ArtifactState, private readonly client: string, private readonly capacity: number) {
    if (!Number.isSafeInteger(capacity) || capacity < 1) throw Error("atomic-ingress.invalid-capacity");
  }
  submit(id: string, work: () => Promise<void>): Promise<void> {
    if (this.retired || !id || this.active.has(id) || this.active.size >= this.capacity) return Promise.reject(Error("atomic-ingress.not-admitted"));
    this.active.add(id);
    const operation = this.tail.then(async () => {
      if (this.retired || this.state.closed || this.state.docAbort.signal.aborted || artifacts.get(this.state.runtimeKey) !== this.state || this.state.openClientInstanceId !== this.client) throw Error("atomic-ingress.stale-owner");
      await work();
    });
    this.tail = operation;
    return operation.finally(() => this.active.delete(id));
  }
  retire(): void { this.retired = true; }
}
