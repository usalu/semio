/** 📤️ Chrome history rows cost one command per batch, keep their order, never hold up a later action and reach the instance that owned them. */
import Ajv2020 from "ajv/dist/2020";
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { SHELL_NOTES_BYTES_PER_COMMAND_V1, SHELL_NOTES_IDLE_MS_V1, SHELL_NOTES_PER_COMMAND_V1, createShellNoteOutboxV1, shellNoteBatchesV1, shellNotesGoFirstV1 } from "../../🟦️.ts";
import schema from "../../🧬️schema/🔣️.json";
import fixture from "../../🧫️fixtures/🔣️.json";

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

const note = (args: unknown) => ({ controllerId: "c", action: "noteShellCommand", args: args as Record<string, unknown> });

const shell = (answer: () => Promise<string> = () => Promise.resolve("applied")) => {
  const commands: { owner?: string; action: string; args?: unknown }[] = [];
  const outbox = createShellNoteOutboxV1<string, string>({ send: (owner, action) => { commands.push({ owner, ...action }); return answer(); }, same: (left, right) => left === right });
  const dispatch = async (action: string): Promise<void> => { outbox.before(action); commands.push({ action }); };
  return { commands, outbox, dispatch };
};

it("sends the queued rows as one command, ahead of the next real command", async () => {
  const { commands, outbox, dispatch } = shell();
  for (const args of fixture.notes) void outbox.add("a", note(args));
  expect(commands).toEqual([]);
  void dispatch("undo");
  expect(commands.map((command) => command.action)).toEqual(["noteShellCommand", "undo"]);
  expect(commands[0]!.args).toEqual(fixture.batched);
  expect(new Ajv2020().compile(schema)(commands[0]!.args)).toBe(true);
  await vi.advanceTimersByTimeAsync(SHELL_NOTES_IDLE_MS_V1);
  expect(commands).toHaveLength(2);
});

it("keeps down, move and up in order while rows wait and the note is still unanswered", () => {
  const { commands, outbox, dispatch } = shell(() => new Promise<string>(() => {}));
  void outbox.add("a", note(fixture.notes[0]));
  for (const action of ["pointerDown", "pointerMove", "pointerUp"]) void dispatch(action);
  expect(commands.map((command) => command.action)).toEqual(["noteShellCommand", "pointerDown", "pointerMove", "pointerUp"]);
});

it("sends after a quiet moment and settles every caller", async () => {
  const { commands, outbox } = shell();
  const first = outbox.add("a", note(fixture.notes[0]));
  await vi.advanceTimersByTimeAsync(SHELL_NOTES_IDLE_MS_V1 - 1);
  const second = outbox.add("a", note(fixture.notes[2]));
  await vi.advanceTimersByTimeAsync(SHELL_NOTES_IDLE_MS_V1 - 1);
  expect(commands).toEqual([]);
  await vi.advanceTimersByTimeAsync(1);
  expect(commands).toHaveLength(1);
  expect(await Promise.all([first, second])).toEqual(["applied", "applied"]);
});

it("never holds more rows than one command carries", () => {
  const { commands, outbox } = shell();
  for (let index = 0; index < SHELL_NOTES_PER_COMMAND_V1 + 1; index += 1) void outbox.add("a", note(fixture.notes[0]));
  expect(commands).toHaveLength(1);
  expect((commands[0]!.args as { followedBy: unknown[] }).followedBy).toHaveLength(SHELL_NOTES_PER_COMMAND_V1 - 1);
  expect(outbox.pending()).toBe(true);
});

it("sends the rows of the instance left behind, to that instance, before queueing for the next one", async () => {
  const { commands, outbox } = shell();
  const left = outbox.add("a", note(fixture.notes[0]));
  void outbox.add("b", note(fixture.notes[2]));
  expect(commands.map((command) => command.owner)).toEqual(["a"]);
  expect(await left).toBe("applied");
  await vi.advanceTimersByTimeAsync(SHELL_NOTES_IDLE_MS_V1);
  expect(commands.map((command) => command.owner)).toEqual(["a", "b"]);
});

it("splits by bytes in order and lets an oversized row travel alone", async () => {
  const sized = (commandId: string, bytes: number) => note({ commandId, inverseArgs: "x".repeat(bytes) });
  const rows = [sized("first", 10), sized("huge", SHELL_NOTES_BYTES_PER_COMMAND_V1 * 2), sized("half", SHELL_NOTES_BYTES_PER_COMMAND_V1 / 2), sized("other half", SHELL_NOTES_BYTES_PER_COMMAND_V1 / 2), sized("last", 10)];
  const names = shellNoteBatchesV1(rows, (row) => row.args).map((batch) => batch.map((row) => row.args.commandId));
  expect(names).toEqual([["first"], ["huge"], ["half"], ["other half", "last"]]);
  const { commands, outbox } = shell();
  const landed = rows.map((row) => outbox.add("a", row));
  void outbox.flush();
  expect(commands.map((command) => (command.args as { commandId: string }).commandId)).toEqual(["first", "huge", "half", "other half"]);
  expect(await Promise.all(landed)).toEqual(rows.map(() => "applied"));
});

it("splits rows with many values before the guest's item limit", () => {
  const rows = Array.from({ length: 4 }, () => ({ detail: Array.from({ length: 200 }, (_, index) => index) }));
  expect(shellNoteBatchesV1(rows, (row) => row).map((batch) => batch.length)).toEqual([2, 2]);
});

it("settles callers with nothing when a send fails", async () => {
  const { outbox } = shell(() => Promise.reject(new Error("gone")));
  const landed = outbox.add("a", note(fixture.notes[0]));
  expect(await Promise.all([outbox.flush(), landed])).toEqual([null, null]);
});

it("lets only commands that record history push the rows out", () => {
  expect(["undo", "createEntity", "hostEvent", "interactionHover", "noteShellCommand"].map(shellNotesGoFirstV1)).toEqual([true, true, false, false, false]);
});
