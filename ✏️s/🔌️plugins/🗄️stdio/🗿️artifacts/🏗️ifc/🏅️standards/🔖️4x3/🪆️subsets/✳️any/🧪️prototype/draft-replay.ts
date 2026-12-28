import { IfcEditHistory, type Ifc4x3Mutation, type IfcEditEvent } from "../🧬️schema/🧬️mutations/🟦️.ts";
import type { IfcSnapshot } from "../🧬️schema/📸️snapshot/🟦️.ts";
import type { IfcIoControl } from "../🚪️io/control.ts";
import type { EditionEdit } from "./edition.ts";

type Ifc4x3Command = { kind: "mutation"; mutation: Ifc4x3Mutation } | { kind: "undo" } | { kind: "redo" };
const invalidCommand = () => new Error("Invalid IFC local draft command");

function commandRecord(value: unknown): Record<string, unknown> {
  if (!value || typeof value !== "object" || Object.getPrototypeOf(value) !== Object.prototype) throw invalidCommand();
  return value as Record<string, unknown>;
}

/** 🧾 Keep only the admitted operation needed to reconstruct each local history transition. */
export function commandsFromIfcHistory(events: readonly IfcEditEvent[]): Ifc4x3Command[] {
  return events.map(event => {
    if (event.kind !== "mutation") return { kind: event.kind };
    if (!event.mutation) throw invalidCommand();
    return { kind: "mutation", mutation: event.mutation };
  });
}

/** 🔁 Replay the exact local command order through the IFC4.3 transaction authority. */
export async function replayIfcDraft(snapshot: IfcSnapshot, commands: readonly unknown[], control: IfcIoControl): Promise<IfcEditHistory | undefined> {
  if (!commands.length) return undefined;
  const options = { signal: control.signal, onProgress: control.progress, yieldEvery: 256 };
  const history = await IfcEditHistory.create(snapshot, "persistedLocal", options);
  for (const [index, raw] of commands.entries()) {
    const command = commandRecord(raw);
    const keys = Object.keys(command);
    let result: IfcEditEvent | undefined;
    if (command.kind === "mutation" && keys.length === 2) {
      const mutation = commandRecord(command.mutation);
      if (typeof mutation.mutation !== "string") throw invalidCommand();
      result = await history.executeAsync(mutation as Ifc4x3Mutation, history.revision, options);
    } else if (command.kind === "undo" && keys.length === 1) {
      result = await history.undoAsync(history.revision, options);
    } else if (command.kind === "redo" && keys.length === 1) {
      result = await history.redoAsync(history.revision, options);
    } else {
      throw invalidCommand();
    }
    if (result?.revision !== index + 1) throw invalidCommand();
  }
  return history;
}

/** 🪪 Admit the small older-edition command envelope before crossing the worker boundary. */
export function readEditionDraftCommands(commands: readonly unknown[]): EditionEdit[] {
  return commands.map(raw => {
    const command = commandRecord(raw), size = Object.keys(command).length;
    if (size === 1 && (command.kind === "undo" || command.kind === "redo")) return { kind: command.kind };
    if (size === 2 && command.kind === "setFileName" && typeof command.value === "string") return { kind: "setFileName", value: command.value };
    if (size === 3 && command.kind === "setObjectType" && typeof command.id === "bigint" && command.id > 0n && typeof command.value === "string") return { kind: "setObjectType", id: command.id, value: command.value };
    if (size === 3 && command.kind === "setLongName" && typeof command.id === "bigint" && command.id > 0n && (typeof command.value === "string" || command.value === null)) return { kind: "setLongName", id: command.id, value: command.value };
    if (size === 3 && command.kind === "setTag" && typeof command.id === "bigint" && command.id > 0n && (typeof command.value === "string" || command.value === null)) return { kind: "setTag", id: command.id, value: command.value };
    if (size === 3 && command.kind === "setDescription" && typeof command.id === "bigint" && command.id > 0n && (typeof command.value === "string" || command.value === null)) return { kind: "setDescription", id: command.id, value: command.value };
    if (size === 3 && command.kind === "set" && typeof command.id === "bigint" && command.id > 0n && (typeof command.value === "string" || command.value === null)) {
      return { kind: "set", id: command.id, value: command.value };
    }
    throw invalidCommand();
  });
}
