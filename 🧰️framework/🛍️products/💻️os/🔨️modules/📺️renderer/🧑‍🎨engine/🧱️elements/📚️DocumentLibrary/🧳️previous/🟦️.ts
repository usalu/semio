/** 🧳️ What happens to the document another one takes the place of: it stays an entry of its own, except an example nobody touched, which would only pile up copies. */
import type { BrowserEntryV1 } from "../../../../../🏪️store/🌐️browser-store/🟦️.ts";

/** 🚪️ Takes leave of the shown document before another one is loaded into its program, in the only safe order: every given input has run, then the document is stored, then its state is read.
 * A tab that lost its write claim stores nothing over the other tab's work and keeps what it has as a document of its own. Whatever cannot be read leaves the document kept. */
export async function leaveDocumentV1(ports: Readonly<{
  /** ⏳️ Whether every given input has run; `false` where it gave up waiting. */
  quiesce(): Promise<boolean | void>;
  archive(): Promise<Uint8Array>;
  claimed(): boolean;
  store(present: Uint8Array): Promise<void>;
  keepCopy(present: Uint8Array): Promise<void>;
  entry(): Promise<BrowserEntryV1 | undefined>;
  revision(): Promise<number | undefined>;
  changes(): Promise<number>;
}>): Promise<Readonly<{ present: Uint8Array; before: Readonly<{ entry: BrowserEntryV1 | undefined; revision: number | undefined; edits: number | undefined }> }>> {
  if ((await ports.quiesce()) === false) throw new Error("document-switch.busy");
  const present = await ports.archive(), claimed = ports.claimed();
  await (claimed ? ports.store(present) : ports.keepCopy(present));
  const before = { entry: await ports.entry(), revision: claimed ? await ports.revision() : undefined, edits: await ports.changes().catch(() => undefined) };
  return { present, before };
}

/** 🩹️ A switch from a program the library no longer holds (an earlier switch failed): what it shows is kept as an entry first, so nothing is loaded over unsaved work, and what the load brought
 * is kept too, so the session stores again. Where the shown state cannot be kept, nothing is loaded and the person is told to export. */
export async function replaceUnattachedV1<T>(ports: Readonly<{ keepPresent(): Promise<void>; load(): Promise<T>; applied(outcome: T): boolean; keepLoaded(): Promise<void>; tell(): void }>): Promise<T> {
  try {
    await ports.keepPresent();
  } catch (error) {
    ports.tell();
    throw error;
  }
  const outcome = await ports.load();
  if (ports.applied(outcome)) await ports.keepLoaded().catch((error: unknown) => {
    console.error("[os-shell] the loaded document could not be kept", error);
    ports.tell();
  });
  return outcome;
}

/** 🔁️ Stores what is on screen again, at once: every way in `ways` is tried in order before this returns; where all of them fail the person is told, and they are tried again with a growing pause for as
 * long as the page is open. */
export async function storeShownAgainV1(ports: Readonly<{ ways: readonly (() => Promise<void>)[]; wait(milliseconds: number): Promise<unknown>; alive(): boolean; failing(retry: () => void): void; recovered(): void }>): Promise<void> {
  let done = false;
  const round = async (): Promise<boolean> => {
    for (const way of ports.ways) {
      if (done || !ports.alive()) return true;
      try {
        await way();
        done = true;
        ports.recovered();
        return true;
      } catch (error) {
        console.error("[os-shell] what is on screen could not be stored", error);
      }
    }
    return false;
  };
  if (await round()) return;
  ports.failing(() => void round());
  void (async () => {
    for (let pause = 1_000; !done && ports.alive(); pause = Math.min(pause * 2, 30_000)) {
      await ports.wait(pause);
      if (await round()) return;
    }
  })();
}

/** 🔀️ Loads another document into the shown program; whichever step fails, what is then on screen is stored again before the failure is passed on. */
export async function switchShownV1<T>(ports: Readonly<{ close(): Promise<void> | void; load(): Promise<T>; applied(outcome: T): boolean; keep(): Promise<void>; rebind(): Promise<void>; recover(loaded: boolean): Promise<void> }>): Promise<T> {
  let loaded = false;
  try {
    await ports.close();
    const outcome = await ports.load();
    if (!ports.applied(outcome)) {
      await ports.rebind();
      return outcome;
    }
    loaded = true;
    await ports.keep();
    return outcome;
  } catch (error) {
    await ports.recover(loaded);
    throw error;
  }
}

/** 🫙️ An example as it was born: still an example (a rename ends that), stored once, and without a single edit. Anything else is kept. */
export async function settlePreviousDocumentV1(previous: Readonly<{ entry: BrowserEntryV1 | undefined; revision: number | undefined; edits: number | undefined }>, discard: (id: string) => Promise<void>): Promise<Readonly<{ kept: boolean }>> {
  const { entry, revision, edits } = previous;
  if (entry === undefined || entry.origin === undefined || revision !== 1 || edits !== 0) return { kept: true };
  await discard(entry.id);
  return { kept: false };
}
