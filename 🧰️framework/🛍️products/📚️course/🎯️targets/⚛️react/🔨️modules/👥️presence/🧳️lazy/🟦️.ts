/** 🧳️ The presence the client starts with: it holds what the client shares and shows no room until the rooms and their socket — a chunk of their own, fetched once the client has shown its first screen — have arrived, then hands over what it holds. The first screen and the overview never wait for them.
 *
 * @see ../🧭️rooms/🟦️.ts — the rooms it stands in for */
import type { Anchor, Cursor } from "@semio-tech/course";
import type { CoursePresenceInput, CoursePresenceOptions, CoursePresenceSnapshot, PresenceChannel } from "../🧭️places/🟦️.ts";
import { loadBounded } from "../../📚️app/📥️bounded-load/🟦️.ts";

const NO_ROOMS: CoursePresenceSnapshot = { tag: undefined, roster: undefined, room: undefined, thinking: undefined, scopes: { room: undefined, thinking: undefined } };

/** 🧳️ Presence that loads its rooms on the side; see the module. The load never rejects loudly — a chunk that cannot be fetched (the device is offline, a redeploy replaced it) is tried a few times with backoff and then again with the next {@link update}, so presence arrives as soon as the chunk does. */
export class LazyPresence implements PresenceChannel {
  private readonly listeners = new Set<() => void>();
  private engine: PresenceChannel | undefined;
  private input: CoursePresenceInput | undefined;
  private cursor: Cursor | undefined;
  private focus: Anchor | undefined;
  private dragged: string | undefined;
  private loading = false;
  private readonly options: CoursePresenceOptions;

  constructor(options: CoursePresenceOptions) {
    this.options = options;
    this.load();
  }

  readonly subscribe = (listener: () => void): (() => void) => {
    this.listeners.add(listener);
    return () => this.listeners.delete(listener);
  };

  readonly getSnapshot = (): CoursePresenceSnapshot => this.engine?.getSnapshot() ?? NO_ROOMS;

  update(input: CoursePresenceInput): void {
    this.input = input;
    this.engine?.update(input);
    this.load();
  }

  point(cursor: Cursor | undefined): void {
    this.cursor = cursor;
    this.engine?.point(cursor);
  }

  focusOn(anchor: Anchor | undefined): void {
    this.focus = anchor;
    this.engine?.focusOn(anchor);
  }

  drag(item: string | undefined): void {
    this.dragged = item;
    this.engine?.drag(item);
  }

  stop(): void {
    this.input = undefined;
    this.cursor = this.focus = this.dragged = undefined;
    this.engine?.stop();
  }

  private load(): void {
    if (this.engine !== undefined || this.loading) return;
    this.loading = true;
    loadBounded(() => import("../🧭️rooms/🟦️.ts"), undefined, this.options.timing)
      .then(({ CoursePresence }) => {
        const engine = new CoursePresence(this.options);
        engine.subscribe(() => this.notify());
        if (this.input !== undefined) engine.update(this.input);
        engine.point(this.cursor);
        engine.focusOn(this.focus);
        engine.drag(this.dragged);
        this.engine = engine;
        this.notify();
      })
      .catch(() => undefined)
      .finally(() => void (this.loading = false));
  }

  private notify(): void {
    for (const listener of this.listeners) listener();
  }
}
