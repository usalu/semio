/** 🩹️ The browser side of `pure.report-fault`: the guest's encoded fault becomes one typed `Error` that ends the call.
 * Self-contained so the generated host shim can inline it (`guestFaultError.toString()`).
 * @see ./🔣️.json — `GuestPanicFaultV1`
 * @see ./🦀️.rs — the guest side that encodes it */

/** 🧯️ The typed fault a guest reports (the framework `Fault` JSON, narrowed to what a host reads). */
export type GuestFaultV1 = Readonly<{ origin: string; code: string; message: string; params?: Readonly<Record<string, string>>; retryable?: boolean }>;

/** 🩹️ The error a host throws out of `report-fault`: its message names code, export, event and location; `fault` carries the record.
 * A guest panic is a trap the host import unwinds before wasm can raise it, so its error carries a `WebAssembly.RuntimeError` as cause. */
export function guestFaultError(bytes: Uint8Array): Error & { readonly fault: GuestFaultV1 } {
  let fault: GuestFaultV1;
  try {
    const value = JSON.parse(new TextDecoder().decode(bytes));
    if (!value || typeof value !== "object" || typeof value.code !== "string" || typeof value.message !== "string") throw new Error("not a fault");
    fault = value;
  } catch {
    fault = { origin: "plugin", code: "plugin.guest-panic", message: "the guest reported an unreadable fault", params: { export: "none" }, retryable: false };
  }
  const params = fault.params ?? {};
  const where = params.file ? ` at ${params.file}:${params.line ?? "?"}:${params.column ?? "?"}` : "";
  const during = `${params.export ?? "none"}${params.event ? ` handling ${params.event}` : ""}`;
  const trap = fault.code === "plugin.guest-panic" ? { cause: new WebAssembly.RuntimeError(fault.message) } : undefined;
  return Object.assign(new Error(`${fault.code}: ${fault.message} (${during}${where})`, trap), { fault });
}
