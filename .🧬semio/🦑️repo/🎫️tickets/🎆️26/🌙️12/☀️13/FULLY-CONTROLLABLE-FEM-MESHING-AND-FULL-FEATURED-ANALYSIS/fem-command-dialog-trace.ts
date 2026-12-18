import { decodeAppCommand, decodeAppFrame } from "@semio-tech/framework/app-channel";
import { typedOperationResult } from "@semio-tech/framework/actor/wire-turn";
import { decodePackValue } from "@semio-tech/framework/packs";

const [file, action, dialog, from, until] = process.argv.slice(2);
if (!file || !action || !dialog) throw Error("Pass a guest trace, action name and dialog ID");
const trace = await Bun.file(file).json();
function findDialog(value: unknown, path: string[]): unknown[] {
  if (!value || typeof value !== "object") return [];
  return Object.entries(value).flatMap(([key, child]) => child === dialog ? [{ path: [...path, key], parent: value }] : findDialog(child, [...path, key]));
}
for (const actor of trace.calls ?? []) {
  for (const call of actor.calls) {
    if (call.function === "stageCommandPage" && call.args[0]?.kind === 1 && call.args[0]?.pageCount === 1) {
      const bytes = Buffer.from(call.args[1].$bytes, "base64");
      if (!bytes.includes(Buffer.from(action))) continue;
      const command = decodeAppCommand(Uint8Array.from(bytes));
      if ("Command" in command) {
        console.log(JSON.stringify({ sequence: call.seq, command: decodePackValue(Uint8Array.from(command.Command.command)) }, (_, value) => typeof value === "bigint" ? String(value) : value));
      }
    } else {
      const offered = findDialog(call.outcome, []);
      if (offered.length) console.log(JSON.stringify({ sequence: call.seq, fn: call.function, offered }));
    }
    if (from && until && call.seq >= Number(from) && call.seq <= Number(until) && call.function === "poll") {
      for (const effect of call.outcome.ok?.effects ?? []) {
        if (effect.tag !== "send-message" || !effect.val.payload?.$bytes) continue;
        const payload = Uint8Array.from(Buffer.from(effect.val.payload.$bytes, "base64"));
        const page = typedOperationResult({ tag: effect.tag, val: { ...effect.val, payload } });
        if (page) {
          console.log(JSON.stringify({ sequence: call.seq, lane: page.lane, token: page.token }, (_, value) => typeof value === "bigint" ? String(value) : value));
        } else {
          try { console.log(JSON.stringify({ sequence: call.seq, appFrame: Object.keys(decodeAppFrame(payload)) })); }
          catch { console.log(JSON.stringify({ sequence: call.seq, message: new TextDecoder().decode(payload).replace(/[^ -~]/g, ".").slice(0, 110) })); }
        }
      }
    }
  }
}
