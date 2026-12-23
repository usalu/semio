/** 🪤️ Tells a wasm trap, which leaves the guest instance unusable, from a fault the guest reported. */
/** 💥️ Whether `error` or one of its causes is a `WebAssembly.RuntimeError`, of this realm or another; self-contained because its text is embedded in the shard worker. */
export function isGuestTrapV1(error: unknown): boolean {
  let value = error as { readonly constructor?: { readonly name?: string }; readonly cause?: unknown } | null | undefined;
  for (let depth = 0; value && typeof value === "object" && depth < 8; depth += 1) {
    if (value.constructor?.name === "RuntimeError") return true;
    value = value.cause as typeof value;
  }
  return false;
}
