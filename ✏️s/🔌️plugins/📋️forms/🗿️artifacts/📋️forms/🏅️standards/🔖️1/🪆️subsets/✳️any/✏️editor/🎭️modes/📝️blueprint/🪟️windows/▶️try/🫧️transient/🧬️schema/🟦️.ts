export interface FormsTryWindowTransient {
  tryValues: Record<string, string[]>;
  viewValues: Record<string, string[]>;
  notice: { questionId: string; code: string; limit: string } | null;
}

export interface FormsTryWindowTransientMutation {
  kind: "snapshot";
  transient: FormsTryWindowTransient;
}

export const applyFormsTryWindowTransientMutation = (_base: FormsTryWindowTransient, mutation: FormsTryWindowTransientMutation): FormsTryWindowTransient => structuredClone(mutation.transient);
