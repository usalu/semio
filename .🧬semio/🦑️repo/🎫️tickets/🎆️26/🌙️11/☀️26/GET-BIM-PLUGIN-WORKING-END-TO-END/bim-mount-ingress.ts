export type MountTransition = Readonly<{
  session: string;
  sequence: number;
  type: 'mount' | 'close';
  windowId: string;
  kind: string;
  incarnation: string;
}>;

type WindowState = { sequence: number; current: MountTransition | null; pending: MountTransition | null; busy: boolean; uncertain: boolean };

const valid = (value: string, limit: number) => typeof value === 'string' && value.length > 0 && value.length <= limit;
const same = (a: MountTransition, b: MountTransition) => !!b && a.session === b.session && a.sequence === b.sequence && a.type === b.type && a.windowId === b.windowId && a.kind === b.kind && a.incarnation === b.incarnation;

export class MountIngress {
  private readonly windows = new Map<string, WindowState>();
  private readonly issued = new Set<string>();

  constructor(private readonly session: string, private readonly issue: () => string, private readonly send: (event: MountTransition) => Promise<MountTransition>) {
    if (!valid(session, 128)) throw new Error('Invalid Worker session');
  }

  private state(windowId: string): WindowState {
    if (!valid(windowId, 512)) throw new Error('Invalid window ID');
    let state = this.windows.get(windowId);
    if (!state) { state = { sequence: 0, current: null, pending: null, busy: false, uncertain: false }; this.windows.set(windowId, state); }
    return state;
  }

  sequence(windowId: string): number { return this.state(windowId).sequence; }
  current(windowId: string): MountTransition | null { return this.state(windowId).current; }
  hasPending(windowId: string): boolean { return this.windows.get(windowId)?.pending != null; }

  private async deliver(state: WindowState): Promise<void> {
    const event = state.pending;
    if (!event) throw new Error('No pending transition');
    const ack = await this.send(event);
    if (!same(event, ack)) throw new Error('Mount transition acknowledgment mismatch');
    state.sequence = event.sequence;
    state.current = event.type === 'mount' ? event : null;
    state.pending = null;
  }

  private event(state: WindowState, type: 'mount' | 'close', windowId: string, kind: string, incarnation: string): MountTransition {
    if (state.sequence >= Number.MAX_SAFE_INTEGER) throw new Error('Mount sequence exhausted');
    return Object.freeze({ session: this.session, sequence: state.sequence + 1, type, windowId, kind, incarnation });
  }

  async mount(windowId: string, kind: string): Promise<MountTransition> {
    const state = this.state(windowId);
    if (state.busy || state.uncertain || state.pending || state.current) throw new Error('Window transition unavailable');
    if (!valid(kind, 512)) throw new Error('Invalid window kind');
    const incarnation = this.issue();
    if (!valid(incarnation, 128) || this.issued.has(incarnation)) throw new Error('Invalid or reused incarnation');
    this.issued.add(incarnation);
    state.pending = this.event(state, 'mount', windowId, kind, incarnation);
    state.busy = true;
    try { await this.deliver(state); return state.current!; } finally { state.busy = false; }
  }

  async close(windowId: string, commit: () => Promise<boolean>): Promise<boolean> {
    const state = this.state(windowId);
    if (state.busy || state.uncertain || state.pending || !state.current) throw new Error('Window transition unavailable');
    const current = state.current;
    if (state.sequence >= Number.MAX_SAFE_INTEGER) throw new Error('Mount sequence exhausted');
    state.busy = true;
    try {
      let committed: boolean;
      try { committed = await commit(); } catch (error) { state.current = null; state.uncertain = true; throw error; }
      if (committed === false) return false;
      if (committed !== true) { state.current = null; state.uncertain = true; throw new Error('Unknown close outcome'); }
      state.pending = this.event(state, 'close', windowId, current.kind, current.incarnation);
      state.current = null;
      await this.deliver(state);
      return true;
    } finally { state.busy = false; }
  }

  async retry(windowId: string): Promise<void> {
    const state = this.state(windowId);
    if (state.busy || !state.pending) throw new Error('No retryable transition');
    state.busy = true;
    try { await this.deliver(state); } finally { state.busy = false; }
  }
}
