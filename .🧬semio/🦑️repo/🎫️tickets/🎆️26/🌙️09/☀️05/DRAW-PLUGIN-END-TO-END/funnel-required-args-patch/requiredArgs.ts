/** 🛡️ The arguments a declared action or command requires (no default) that a dispatch omits; the shell refuses before anything crosses to the guest, so a malformed action never holds an operation source. */
export function missingRequiredArgumentsV1(definition: { readonly args?: readonly { readonly id: string; readonly required: boolean; readonly default?: unknown }[] | null } | null | undefined, args: unknown): readonly string[] {
  const given = typeof args === "object" && args !== null && !Array.isArray(args) ? (args as Record<string, unknown>) : {};
  return (definition?.args ?? []).filter((argument) => argument.required && argument.default === undefined && (given[argument.id] === undefined || given[argument.id] === null)).map((argument) => argument.id);
}
