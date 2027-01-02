import type { MountTransition } from './bim-mount-ingress';

type WindowState = {
  sequence: number;
  last: MountTransition | null;
  current: MountTransition | null;
  painted: number | null;
  pending: { event: MountTransition; mount: MountTransition; running: Promise<MountTransition> | null } | null;
};

const validText = (value: unknown, limit: number): value is string => typeof value === 'string' && value.length > 0 && value.length <= limit;
const validNumber = (value: unknown): value is number => typeof value === 'number' && Number.isSafeInteger(value) && value > 0;
const same = (a: MountTransition | null, b: MountTransition): boolean => !!a && a.session === b.session && a.sequence === b.sequence && a.type === b.type && a.windowId === b.windowId && a.kind === b.kind && a.incarnation === b.incarnation;

export class MountReceiver {
  private readonly windows = new Map<string, WindowState>();

  constructor(private readonly session: string, private readonly settle: (mount: MountTransition, close: MountTransition) => Promise<void>, private readonly limit = 4096) {
    if (!validText(session, 128) || !validNumber(limit) || limit > 4096) throw Error('Invalid mount receiver configuration');
  }

  current(windowId: string): MountTransition | null { return this.windows.get(windowId)?.current ?? null; }

  paint(mount: MountTransition, revision: number): boolean {
    const state = this.windows.get(mount?.windowId);
    if (!state || !validNumber(revision) || !same(state.current, mount) || (state.painted !== null && revision < state.painted)) return false;
    state.painted = revision;
    return true;
  }

  admits(mount: MountTransition, revision: number): boolean {
    const state = this.windows.get(mount?.windowId);
    return !!state && validNumber(revision) && same(state.current, mount) && state.painted === revision;
  }

  async receive(raw: MountTransition): Promise<MountTransition> {
    if (!raw || raw.session !== this.session || !validNumber(raw.sequence) || (raw.type !== 'mount' && raw.type !== 'close') || !validText(raw.windowId, 512) || !validText(raw.kind, 512) || !validText(raw.incarnation, 128)) throw Error('Invalid mount transition');
    const event: MountTransition = Object.freeze({ session: raw.session, sequence: raw.sequence, type: raw.type, windowId: raw.windowId, kind: raw.kind, incarnation: raw.incarnation });
    let state = this.windows.get(event.windowId);
    if (!state) {
      if (this.windows.size >= this.limit || event.sequence !== 1 || event.type !== 'mount') throw Error('Mount transition unavailable');
      state = { sequence: 0, last: null, current: null, painted: null, pending: null };
      this.windows.set(event.windowId, state);
    }
    if (state.pending) {
      if (!same(state.pending.event, event)) throw Error('Mount transition pending');
      return this.finishClose(state);
    }
    if (same(state.last, event)) return state.last!;
    if (state.sequence >= Number.MAX_SAFE_INTEGER || event.sequence !== state.sequence + 1) throw Error('Mount transition out of order');
    if (event.type === 'mount') {
      if (state.current) throw Error('Window already mounted');
      state.sequence = event.sequence;
      state.last = event;
      state.current = event;
      state.painted = null;
      return event;
    }
    const mount = state.current;
    if (!mount || mount.kind !== event.kind || mount.incarnation !== event.incarnation) throw Error('Mount close mismatch');
    state.current = null;
    state.painted = null;
    state.pending = { event, mount, running: null };
    return this.finishClose(state);
  }

  private finishClose(state: WindowState): Promise<MountTransition> {
    const pending = state.pending!;
    if (pending.running) return pending.running;
    const running = Promise.resolve().then(() => this.settle(pending.mount, pending.event)).then(() => {
      state.sequence = pending.event.sequence;
      state.last = pending.event;
      state.pending = null;
      return pending.event;
    }).finally(() => { pending.running = null; });
    pending.running = running;
    return running;
  }
}
