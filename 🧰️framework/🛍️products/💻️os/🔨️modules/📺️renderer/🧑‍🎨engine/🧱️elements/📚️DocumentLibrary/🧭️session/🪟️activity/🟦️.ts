import { createDocumentSwitchesV1, createOpeningStateV1 } from "../../../🏛️ShellHost/🔀️document-switch/🟦️.ts";
import { createOpeningSignalsV1 } from "../🟦️.ts";

function createDocumentActivityV1() {
  return Object.freeze({
    documentSwitchesV1: createDocumentSwitchesV1(),
    openingStateV1: createOpeningStateV1(),
    ...createOpeningSignalsV1(),
  });
}

const activities = new WeakMap<object, ReturnType<typeof createDocumentActivityV1>>();

/** 🪟️ All windows of a shell share one opening and its camera acknowledgements. */
export function documentActivityForRootV1(root: object) {
  const current = activities.get(root);
  if (current) return current;
  const activity = createDocumentActivityV1();
  activities.set(root, activity);
  return activity;
}
