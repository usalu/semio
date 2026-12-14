/** 👷️ Worker thread of {@link CheckPool}: receives an asset and its context, then runs the tasks it is dealt and answers with their results.
 *
 * @see ../🧵️pool/🟦️.ts */
import { parentPort } from "node:worker_threads";
import type { Asset } from "../../../../🧬️schema/🟦️.ts";
import { type CheckContext, type CheckTask, resolutionMemo, runCheckTask } from "../🟦️.ts";

type Message = { readonly type: "init"; readonly asset: Asset; readonly context: CheckContext } | { readonly type: "task"; readonly id: number; readonly task: CheckTask };

let asset: Asset | undefined;
let context: CheckContext | undefined;
let memo: ReturnType<typeof resolutionMemo> | undefined;

parentPort?.on("message", (message: Message) => {
  if (message.type === "init") {
    asset = message.asset;
    context = message.context;
    memo = resolutionMemo(asset, context.authored);
    return;
  }
  try {
    parentPort!.postMessage({ id: message.id, result: runCheckTask(asset!, context!, message.task, memo!) });
  } catch (error) {
    parentPort!.postMessage({ id: message.id, error: (error as Error).stack ?? String(error) });
  }
});
