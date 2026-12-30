export interface FormsTryWindowConfig {
  currentStepIndex: number; submittedResponseId?: string | null; currentPage?: number; started?: boolean; reviewing?: boolean; attempted?: boolean; refusals?: number; seenJson?: string; answersJson?: string; shuffleSeed?: number; delivered?: boolean;
}

export type FormsTryWindowConfigMutation =
  | { kind: "set-current-step-index"; value: number }
  | { kind: "set-submitted-response-id"; value: string | null }
  | { kind: "set-current-page" | "set-refusals" | "set-shuffle-seed"; value: number }
  | { kind: "set-started" | "set-reviewing" | "set-attempted" | "set-delivered"; value: boolean }
  | { kind: "set-seen-json" | "set-answers-json"; value: string };

export const applyFormsTryWindowConfigMutation = (base: FormsTryWindowConfig, mutation: FormsTryWindowConfigMutation): FormsTryWindowConfig => {
  const next = structuredClone(base);
  if (mutation.kind === "set-current-step-index") next.currentStepIndex = mutation.value;
  else if (mutation.kind === "set-submitted-response-id") {
    if (mutation.value === null) delete next.submittedResponseId;
    else next.submittedResponseId = mutation.value;
  } else {
    const key = ({ "set-current-page": "currentPage", "set-started": "started", "set-reviewing": "reviewing", "set-attempted": "attempted", "set-refusals": "refusals", "set-seen-json": "seenJson", "set-answers-json": "answersJson", "set-shuffle-seed": "shuffleSeed", "set-delivered": "delivered" } as const)[mutation.kind];
    if (mutation.value) Object.assign(next, { [key]: mutation.value });
    else delete next[key];
  }
  return next;
};
