/** 📓️ Holds the history rows of shell chrome and hands them to the guest as one command, instead of one command per row: before the next
 * real command, after a quiet moment, when the page is hidden, before the program changes, or at once for a caller that must see the row land.
 * Nothing here waits for a send, so a queued batch never lets a later action overtake an earlier one. The command log lives and dies with
 * the plugin instance, so nothing is persisted here. */
import type { ActionDescriptor } from "@semio-tech/framework";

export const SHELL_NOTES_PER_COMMAND_V1 = 16;
export const SHELL_NOTES_IDLE_MS_V1 = 1000;
/** ⚖️ A command takes 64 KiB and 512 values; both bounds leave room for the invocation around the rows. */
export const SHELL_NOTES_BYTES_PER_COMMAND_V1 = 48 * 1024;
export const SHELL_NOTES_VALUES_PER_COMMAND_V1 = 448;

const PASSIVE_ACTIONS = new Set(["noteShellCommand", "hostEvent", "interactionHover"]);

/** 🚦️ Whether queued rows have to reach the guest before `action`, so that the history and undo see them in the order they happened.
 * Pointer and host notices record no row, so they pass. */
export function shellNotesGoFirstV1(action: string): boolean {
  return !PASSIVE_ACTIONS.has(action);
}

const encoder = new TextEncoder();

function values(value: unknown): number {
  return value !== null && typeof value === "object" ? Object.values(value).reduce<number>((sum, entry) => sum + values(entry), 1) : 1;
}

/** 🔪️ Cuts rows, in order, into runs one command can carry; a row too large for any run travels alone, as a single note did before. */
export function shellNoteBatchesV1<T>(rows: readonly T[], args: (row: T) => unknown): T[][] {
  const batches: T[][] = [];
  let bytes = 0;
  let count = 0;
  for (const row of rows) {
    const rowBytes = encoder.encode(JSON.stringify(args(row)) ?? "").length;
    const rowValues = values(args(row));
    const batch = batches.at(-1);
    if (batch === undefined || batch.length >= SHELL_NOTES_PER_COMMAND_V1 || bytes + rowBytes > SHELL_NOTES_BYTES_PER_COMMAND_V1 || count + rowValues > SHELL_NOTES_VALUES_PER_COMMAND_V1) {
      batches.push([row]);
      bytes = rowBytes;
      count = rowValues;
    } else {
      batch.push(row);
      bytes += rowBytes;
      count += rowValues;
    }
  }
  return batches;
}

export type ShellNoteOutboxV1<O, R> = Readonly<{
  add(owner: O, note: ActionDescriptor): Promise<R | null>;
  flush(): Promise<R | null>;
  before(action: string): void;
  pending(): boolean;
}>;

/** 📤️ `send` is one guest command for the instance that owned the rows when they were queued, whether or not it is still in front;
 * `same` says whether two owners are that one instance. */
export function createShellNoteOutboxV1<O, R>(port: Readonly<{ send(owner: O, action: ActionDescriptor): Promise<R | null>; same(left: O, right: O): boolean }>): ShellNoteOutboxV1<O, R> {
  type Row = Readonly<{ note: ActionDescriptor; settle(outcome: R | null): void }>;
  let queue: Row[] = [];
  let owner: O | undefined;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const flush = (): Promise<R | null> => {
    clearTimeout(timer);
    const rows = queue;
    const target = owner as O;
    queue = [];
    let last: Promise<R | null> = Promise.resolve(null);
    for (const batch of shellNoteBatchesV1(rows, (row) => row.note.args)) {
      const [first, ...rest] = batch.map((row) => row.note);
      const action = rest.length === 0 ? first! : { ...first!, args: { ...(first!.args as Record<string, unknown>), followedBy: rest.map((note) => note.args) } };
      last = port.send(target, action).catch(() => null);
      void last.then((outcome) => batch.forEach((row) => row.settle(outcome)));
    }
    return last;
  };
  return {
    add(noteOwner, note) {
      if (queue.length > 0 && !port.same(owner as O, noteOwner)) void flush();
      owner = noteOwner;
      const landed = new Promise<R | null>((settle) => queue.push({ note, settle }));
      clearTimeout(timer);
      if (queue.length >= SHELL_NOTES_PER_COMMAND_V1) void flush();
      else timer = setTimeout(() => void flush(), SHELL_NOTES_IDLE_MS_V1);
      return landed;
    },
    flush,
    before(action) {
      if (queue.length > 0 && shellNotesGoFirstV1(action)) void flush();
    },
    pending: () => queue.length > 0,
  };
}
