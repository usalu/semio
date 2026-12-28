/** ✏️ Edit-while-opening law: an edit a person makes while the stored document is still being taken is never lost and never
 * makes the store hold less than it held, through the real read-back route, save policy and browser store lane. A program
 * that already holds the stored document merges what is read; one that does not hold it loads it. Neither writes before the
 * read is taken. A merge the program refuses never closes and never overwrites the stored document. */
import { expect, test } from "bun:test";
import { FolderArchivePersistenceV1, FolderReadBackRouteV1, type FolderReadBackPortsV1 } from "../../🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🗨️dialog-origin/🛂️admission/📄️document/🟦️.ts";
import { keepUnmergedV1 } from "../../🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/📚️DocumentLibrary/🧭️session/🟦️.ts";
import { createBrowserStoreV1, memoryRecordStoreV1 } from "../../🔨️modules/🏪️store/🌐️browser-store/🟦️.ts";
import { createBrowserArchiveLaneV1 } from "../../🔨️modules/🏪️store/🌐️browser-store/🛤️archive-lane/🟦️.ts";

const turn = () => new Promise((resolve) => setTimeout(resolve, 0));

/** 🎭️ A stored document of one event, a program as the shell started it, and an attach whose read-back is held open. */
async function opening(programHoldsDocument: boolean, taken: "arrives" | "refused") {
  const store = await createBrowserStoreV1(memoryRecordStoreV1()), lane = createBrowserArchiveLaneV1(async () => store), epoch = await store.claim("drawing");
  const put = (text: string) => lane.request("drawing", { method: "PUT", body: new TextEncoder().encode(text), epoch });
  const stored = async () => new TextDecoder().decode((await store.read("drawing"))!.bytes);
  await lane.request("drawing");
  await put("stored");
  let program = programHoldsDocument ? ["stored"] : ["birth"];
  const persistence = new FolderArchivePersistenceV1(async () => { await put(program.join(",")); });
  persistence.suspend();
  const route = new FolderReadBackRouteV1<string>(persistence, programHoldsDocument);
  let release!: () => void;
  const held = new Promise<void>((resolve) => { release = resolve; });
  const ports: FolderReadBackPortsV1<string> = {
    merge: async (archive) => {
      await held;
      const theirs = archive.split(",");
      const added = theirs.filter((event) => !program.includes(event));
      program = [...program, ...added];
      return { kind: "merged", merged: added.length, ahead: program.filter((event) => !theirs.includes(event)).length };
    },
    load: async (archive) => {
      await held;
      if (taken === "refused") throw new Error("format.newer: unknown field");
      program = archive.split(",");
      return true;
    },
    cancelled: () => false,
    detach: async () => {},
    history: async () => {},
    refresh: async () => {},
  };
  const read = route.archive(await (await lane.request("drawing")).text(), () => true, ports);
  await turn();
  const edit = async (event: string) => { program.push(event); await persistence.published(); };
  return { edit, stored, finish: async () => { release(); await read; await turn(); }, shown: () => program.join(",") };
}

test("a program that holds its stored document keeps every edit made while the store is read", async () => {
  const run = await opening(true, "arrives");
  await run.edit("during");
  await run.finish();
  await run.edit("after");
  expect([run.shown(), await run.stored()]).toEqual(["stored,during,after", "stored,during,after"]);
});

test("a program that does not hold the document writes nothing until it has taken it", async () => {
  const run = await opening(false, "arrives");
  await run.edit("during");
  expect(await run.stored()).toBe("stored");
  await run.finish();
  expect([run.shown(), await run.stored()]).toEqual(["stored", "stored"]);
});

test("a document the program refuses is never written over, whatever is drawn during and after the refusal", async () => {
  const run = await opening(false, "refused");
  await run.edit("during");
  await run.finish();
  await run.edit("after");
  expect(await run.stored()).toBe("stored");
});

/** 🧱️ A guest that refuses the merge of what was first read: the stored bytes, the shown program and the drawings kept apart. */
async function refusing(refusal: "answers" | "throws", keeps: boolean) {
  let program = "stored", saves = 0;
  const apart: string[] = [], told: string[] = [], last: { drawn?: Uint8Array } = {};
  const persistence = new FolderArchivePersistenceV1(async () => { saves += 1; });
  persistence.suspend();
  const route = new FolderReadBackRouteV1<string>(persistence, true);
  const bytes = (text: string) => new TextEncoder().encode(text);
  let detached = false, covered = false;
  const ports: FolderReadBackPortsV1<string> = {
    merge: async () => {
      if (refusal === "throws") throw new Error("guest trap");
      return { kind: "unmergeable" };
    },
    load: async (archive) => { program = archive; return true; },
    cancelled: () => false,
    detach: async () => { detached = true; },
    history: async () => {},
    refresh: async () => {},
    recover: (stored) => keepUnmergedV1({
      signal: new AbortController().signal,
      current: () => true,
      stored: bytes(stored),
      patience: 10,
      last,
      cover: () => { covered = true; return () => { covered = false; }; },
      quiesce: async () => {},
      program: async () => bytes(program),
      keep: async (drawn) => {
        if (!keeps) throw new Error("quota");
        apart.push(new TextDecoder().decode(drawn));
        return "Recovered drawing";
      },
      told: (name) => told.push(name),
      failed: () => told.push("failed"),
    }),
  };
  return {
    draw: async (event = "drawn") => { program = `${program},${event}`; await persistence.published(); },
    read: (archive = "stored") => route.archive(archive, () => true, ports),
    fill: () => { keeps = false; },
    seen: () => ({ program, apart, told, saves, detached, covered, awaiting: persistence.awaiting }),
  };
}

for (const refusal of ["answers", "throws"] as const) {
  test(`a refused merge (${refusal}) without an edit loads the stored document as before`, async () => {
    const run = await refusing(refusal, true);
    expect(await run.read()).toBe("held");
    expect(run.seen()).toEqual({ program: "stored", apart: [], told: [], saves: 0, detached: false, covered: false, awaiting: false });
  });

  test(`a refused merge (${refusal}) after an edit keeps the drawing apart, never writes over the stored one and never closes`, async () => {
    const run = await refusing(refusal, true);
    await run.draw();
    expect(await run.read()).toBe("held");
    expect(run.seen()).toEqual({ program: "stored", apart: ["stored,drawn"], told: ["Recovered drawing"], saves: 0, detached: false, covered: false, awaiting: false });
  });
}

test("when the drawing cannot be kept apart it stays on screen and nothing is written", async () => {
  const run = await refusing("answers", false);
  await run.draw();
  expect(await run.read()).toBe("superseded");
  expect(run.seen()).toEqual({ program: "stored,drawn", apart: [], told: ["failed"], saves: 0, detached: false, covered: false, awaiting: true });
});

test("two replacing reads in a row, each after a fresh edit, keep both edits reachable and no equal copy twice", async () => {
  const run = await refusing("answers", true);
  await run.read();
  await run.draw("one");
  expect(await run.read("theirs")).toBe("held");
  await run.draw("two");
  expect(await run.read("third")).toBe("held");
  expect(await run.read("third")).toBe("held");
  expect(run.seen().apart).toEqual(["stored,one", "theirs,two"]);
  expect(run.seen().program).toBe("third");
});

test("a later replacing read that cannot keep the drawing replaces nothing and writes nothing", async () => {
  const run = await refusing("answers", true);
  await run.read();
  await run.draw("one");
  run.fill();
  expect(await run.read("theirs")).toBe("superseded");
  const saves = run.seen().saves;
  await run.draw("two");
  expect([run.seen().program, run.seen().saves, run.seen().told, run.seen().awaiting]).toEqual(["stored,one,two", saves, ["failed"], true]);
});
