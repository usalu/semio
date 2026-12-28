/** 🚪️ Waits outside the input lane for an export's original owner to become ready. */
export async function waitForExportOpeningV1(options: Readonly<{ current(): boolean; opening(): boolean; now(): number; pause(): Promise<void>; deadline: number }>): Promise<"ready" | "retired" | "timeout"> {
  for (;;) {
    if (!options.current()) return "retired";
    if (!options.opening()) return "ready";
    if (options.now() >= options.deadline) return "timeout";
    await options.pause();
  }
}

/** 📤️ Identifies declared transfer exports without admitting imports or document writes. */
export function isReadOnlyTransferExportV1(id: string, command: Readonly<{ kind?: string; category?: string; semantics?: Readonly<{ effects?: Readonly<{ writes?: readonly unknown[]; external?: boolean }> }> }> | null | undefined): boolean {
  return /^export[A-Z]/u.test(id) && command?.kind === "shell" && command.category === "transfer" && command.semantics?.effects?.external === false && (command.semantics.effects.writes?.length ?? 0) === 0;
}
