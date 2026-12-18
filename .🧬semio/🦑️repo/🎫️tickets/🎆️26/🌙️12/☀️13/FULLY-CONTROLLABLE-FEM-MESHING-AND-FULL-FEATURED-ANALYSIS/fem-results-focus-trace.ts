import { decodePackValue } from "@semio-tech/framework/packs";
import { decodeAppCommand } from "@semio-tech/framework/app-channel";

const trace = await Bun.file(process.argv[2]).json();
for (const actor of trace.calls ?? []) {
  for (const call of actor.calls) {
    if (call.function === "poll") {
      for (const patch of call.outcome.ok?.uiPatches ?? []) {
        if (!patch.surface.surface.endsWith(".panel.results")) continue;
        for (const operation of patch.ops ?? []) {
          if (operation.tag === "upsert" && operation.val.node?.$bytes) {
            const node = decodePackValue(Buffer.from(operation.val.node.$bytes, "base64")) as any;
            if (node.key?.endsWith(".speed.control")) console.log(JSON.stringify({ sequence: call.seq, initialSpeed: node }, (_, val) => typeof val === "bigint" ? String(val) : val));
          } else if (operation.tag === "set-component" && operation.val.component?.$bytes) {
            const component = decodePackValue(Buffer.from(operation.val.component.$bytes, "base64")) as any;
            if (component.type === "slider") console.log(JSON.stringify({ sequence: call.seq, node: operation.val.node.$int, slider: component.value }));
          }
        }
      }
    }
    if (call.function === "stageCommandPage" && call.args[0]?.kind === 1 && call.args[0]?.pageCount === 1) {
      const bytes = Buffer.from(call.args[1].$bytes, "base64");
      if (["setResultAnimation", "resetWindowSettings"].some(action => bytes.includes(Buffer.from(action)))) {
        const command = decodeAppCommand(Uint8Array.from(bytes));
        if ("Command" in command) {
          const value = decodePackValue(Uint8Array.from(command.Command.command));
          console.log(JSON.stringify({ sequence: call.seq, value }, (_, val) => typeof val === "bigint" ? String(val) : val));
        }
      }
    }
    if (call.function !== "admitActorInput" || !call.args[0]?.$bytes) continue;
    const event = decodePackValue(Uint8Array.from(Buffer.from(call.args[0].$bytes, "base64")));
    for (const entry of (event as any).events ?? []) {
      if (entry.tag !== "surface-visible" || !String(entry.val.bodyKey).endsWith("results-panel")) continue;
      const view = decodePackValue(entry.val.viewState) as { focusedWindowId?: string; windowId?: string };
      console.log(JSON.stringify({ sequence: call.seq, surface: entry.val.surface.surface, focus: view.focusedWindowId, window: view.windowId }));
    }
  }
}
