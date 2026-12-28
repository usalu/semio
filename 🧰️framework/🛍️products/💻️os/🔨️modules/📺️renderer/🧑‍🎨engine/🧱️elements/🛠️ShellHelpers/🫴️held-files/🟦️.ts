/** 🫴️ Picked files the shell keeps for one follow-up request, by reference; twin of the manifest's `HeldFiles`. */
export const HELD_FILE_ARG = "heldFile";
/** ⏱️ How long the shell keeps a file nobody asks for. */
export const HELD_FILE_MILLISECONDS = 600_000;

/** 🗄️ The files the shell holds, one per owner. */
export class HeldFilesV1<T> {
  private last = 0;
  private held: { token: number; owner: string; since: number; file: T }[] = [];
  hold(owner: string, file: T, now: number): number {
    this.expire(now);
    this.close(owner);
    this.held.push({ token: ++this.last, owner, since: now, file });
    return this.last;
  }
  take(token: unknown, now: number): T | undefined {
    this.expire(now);
    const at = this.held.findIndex((entry) => entry.token === token);
    return at < 0 ? undefined : this.held.splice(at, 1)[0]!.file;
  }
  release(token: unknown): void {
    this.held = this.held.filter((entry) => entry.token !== token);
  }
  close(owner: string): void {
    this.held = this.held.filter((entry) => entry.owner !== owner);
  }
  expire(now: number): void {
    this.held = this.held.filter((entry) => now - entry.since < HELD_FILE_MILLISECONDS);
  }
}

/** 🗂️ The shell's one holder of picked files. */
export const heldPickedFilesV1 = new HeldFilesV1<File>();

type DeclaringApp = Readonly<{ commands?: readonly Readonly<{ id: string; args?: readonly Readonly<{ id: string }>[] }>[]; modes?: readonly Readonly<{ commands?: DeclaringApp["commands"] }>[] }>;

/** 🔎️ Whether the command `action` of an app takes a held file. */
export function declaresHeldFileV1(app: unknown, action: string): boolean {
  const declared = app as DeclaringApp | undefined;
  return [...(declared?.commands ?? []), ...(declared?.modes ?? []).flatMap((mode) => mode.commands ?? [])].some((command) => command.id === action && (command.args ?? []).some((arg) => arg.id === HELD_FILE_ARG));
}

/** 🎟️ The arguments of an import of files a person picked or dropped: a single file of a command that takes it is held under `owner` and named; arguments that already name one stay. The file is forgotten after the time limit even when nothing asks. */
export function holdPickedFileV1(app: unknown, owner: string, action: string, args: Readonly<Record<string, unknown>> | undefined, files: readonly File[]): Readonly<Record<string, unknown>> | undefined {
  if (files.length !== 1 || args?.[HELD_FILE_ARG] !== undefined || !declaresHeldFileV1(app, action)) return args;
  const token = heldPickedFilesV1.hold(owner, files[0]!, Date.now());
  setTimeout(() => heldPickedFilesV1.release(token), HELD_FILE_MILLISECONDS);
  return { ...args, [HELD_FILE_ARG]: token };
}
