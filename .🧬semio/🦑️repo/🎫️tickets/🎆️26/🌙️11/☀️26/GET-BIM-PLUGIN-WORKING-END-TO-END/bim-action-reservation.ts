import { MountReceiver } from './bim-mount-receiver';
import type { MountTransition } from './bim-mount-ingress';

type Paint = Readonly<{ mount: MountTransition; revision: number }>;
type Wait<Owner extends object, Operation> = (owner: Owner, operation: Operation) => Promise<void>;
type Entry = { done: Promise<void>; finish: () => void };
const key = (mount: MountTransition) => JSON.stringify([mount.session, mount.sequence, mount.type, mount.windowId, mount.kind, mount.incarnation]);

/** 🧷 Holds pre-turn actions until rejection or exact operation settlement. */
export class ActionReservations<Owner extends object = object, Operation = unknown> {
  readonly receiver: MountReceiver;
  private readonly entries = new Map<string, Set<Entry>>();
  private closed = false;

  constructor(session: string, private readonly owner: object, settle: (mount: MountTransition, close: MountTransition) => Promise<void>, private readonly wait: Wait<Owner, Operation>) {
    this.receiver = new MountReceiver(session, async (mount, close) => {
      await this.drain(mount);
      if (this.closed) throw Error("Mount reservation owner retired");
      await settle(mount, close);
    });
  }

  reserve(owner: object, actionOwner: Owner, paint: Paint): ActionReservation<Owner, Operation> | null {
    if (this.closed || owner !== this.owner || !this.receiver.admits(paint.mount, paint.revision)) return null;
    const id = key(paint.mount);
    let rows = this.entries.get(id);
    if (!rows) this.entries.set(id, rows = new Set());
    const held = rows;
    let resolve!: () => void;
    const done = new Promise<void>(r => { resolve = r; });
    const entry: Entry = { done, finish: () => { held.delete(entry); if (!held.size) this.entries.delete(id); resolve(); } };
    held.add(entry);
    return new ActionReservation(actionOwner, entry.finish, this.wait);
  }

  close(): void {
    this.closed = true;
    for (const rows of this.entries.values()) for (const entry of rows) entry.finish();
  }

  private async drain(mount: MountTransition): Promise<void> {
    await Promise.all(Array.from(this.entries.get(key(mount)) ?? [], entry => entry.done));
  }
}

/** 🔒 Binds an admitted action to its owner and, once started, its operation. */
export class ActionReservation<Owner extends object = object, Operation = unknown> {
  private state: 'admitted' | 'started' | 'done' = 'admitted';
  private operation: Operation | undefined;
  private running = false;
  constructor(private readonly owner: Owner, private readonly finish: () => void, private readonly wait: Wait<Owner, Operation>) {}

  noJob(owner: Owner): void {
    if (owner !== this.owner || this.state !== 'admitted') throw Error('Action reservation mismatch');
    this.state = 'done'; this.finish();
  }

  finishUnstarted(owner: Owner): void {
    if (owner !== this.owner) throw Error('Action reservation mismatch');
    if (this.state === 'admitted') this.noJob(owner);
  }

  prepareStarted(owner: Owner, operation: Operation): void {
    if (owner !== this.owner || this.state !== 'admitted' || operation == null) throw Error('Action reservation mismatch');
    this.state = 'started'; this.operation = operation;
  }

  started(owner: Owner, operation: Operation): Promise<void> {
    this.prepareStarted(owner, operation);
    return this.retry(owner);
  }

  async retry(owner: Owner): Promise<void> {
    if (owner !== this.owner || this.state !== 'started' || this.running || this.operation === undefined) throw Error('Action reservation mismatch');
    this.running = true;
    try { await this.wait(this.owner, this.operation); this.state = 'done'; this.finish(); }
    finally { this.running = false; }
  }
}
