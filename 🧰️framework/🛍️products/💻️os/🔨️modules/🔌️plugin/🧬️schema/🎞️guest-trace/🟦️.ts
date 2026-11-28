/** 🎞️ The browser side of the guest trace: a recorder that wraps one activation's raw component exports and its host shim, and the one JSON
 * projection of jco values that the native replayer reads back. `guestTraceValue` and `guestTraceRecorder` are self-contained so the
 * generated component bridge can inline them (`.toString()`); the recorder names `guestTraceValue` and nothing else.
 * @see ./🔣️.json — `GuestTraceV1`
 * @see ../../🖥️host/🔧️engine/🎞️guest-trace-replay/🦀️.rs — the replayer */

/** 🏷️ The schema id every guest trace carries. */
export const GUEST_TRACE_SCHEMA = "semio.plugin.guest-trace/v1";

/** 📏️ The calls one recorder keeps before it marks its trace truncated. */
export const GUEST_TRACE_MAXIMUM_CALLS = 262_144;

/** 🔣️ One projected jco value. */
export type GuestTraceValueV1 = boolean | number | string | null | readonly GuestTraceValueV1[] | { readonly [key: string]: GuestTraceValueV1 };

/** 🎯️ How one call ended. */
export type GuestTraceOutcomeV1 = { readonly ok: GuestTraceValueV1 } | { readonly err: GuestTraceValueV1 } | { readonly trap: string } | { readonly pending: true };

/** 📞️ One call across the component boundary. */
export type GuestTraceCallV1 = { readonly seq: number; readonly side: "export" | "import"; readonly interface: string; readonly function: string; readonly args: readonly GuestTraceValueV1[]; outcome: GuestTraceOutcomeV1 };

/** 🎞️ One activation's trace. */
export type GuestTraceV1 = { readonly schema: typeof GUEST_TRACE_SCHEMA; readonly actorId: string; readonly activationGeneration: { readonly $int: string }; readonly component: string | null; readonly wasmSha256: string | null; readonly truncated: boolean; readonly calls: readonly GuestTraceCallV1[] };

/** 🧾️ What the bridge knows about the activation it records. */
export type GuestTraceHeaderV1 = { readonly actorId: string; readonly activationGeneration: bigint; readonly component: string | null; readonly wasmSha256: string | null };

/** 🎞️ The recorder of one activation. */
export type GuestTraceRecorderV1 = { exports<T extends object>(instance: T): T; host<T extends object>(shim: T): T; take(): GuestTraceV1 };

/** 🔣️ Projects one jco value: 64-bit integers to `{$int}`, `list<u8>` to `{$bytes}` (base64), other typed arrays to arrays, an absent option to
 * `{$none}`, a non-finite float to `{$float}`, records to their own fields; functions are dropped. */
export function guestTraceValue(value: unknown): GuestTraceValueV1 {
  if (value === undefined) return { $none: true };
  if (value === null || typeof value === "boolean" || typeof value === "string") return value;
  if (typeof value === "number") return Number.isFinite(value) ? value : { $float: String(value) };
  if (typeof value === "bigint") return { $int: value.toString() };
  if (value instanceof Uint8Array) {
    let binary = "";
    for (let start = 0; start < value.length; start += 32_768) binary += String.fromCharCode(...value.subarray(start, start + 32_768));
    return { $bytes: btoa(binary) };
  }
  if (ArrayBuffer.isView(value)) return Array.from(value as unknown as ArrayLike<unknown>, guestTraceValue);
  if (Array.isArray(value)) return value.map(guestTraceValue);
  if (typeof value === "object") {
    const fields: Record<string, GuestTraceValueV1> = {};
    for (const [key, field] of Object.entries(value)) if (typeof field !== "function") fields[key] = guestTraceValue(field);
    return fields;
  }
  return String(value);
}

/** 🎞️ Records one activation: `exports(instance)` wraps every function of every interface of the raw jco instance, `host(shim)` wraps every
 * import of the host shim (the bridge-private `__` doors stay unwrapped), and `take()` returns the trace so far. Each call is projected the
 * moment it begins, so later mutation of a passed buffer cannot change it; its outcome is filled in when it settles, a thrown value with a
 * `payload` (jco's `result` error) as `err`, any other throw as `trap`. */
export function guestTraceRecorder(header: GuestTraceHeaderV1, maximumCalls: number): GuestTraceRecorderV1 {
  const calls: GuestTraceCallV1[] = [];
  let truncated = false;
  let seq = 0;
  const failure = (error: any): GuestTraceOutcomeV1 => error !== null && typeof error === "object" && "payload" in error ? { err: guestTraceValue(error.payload) } : { trap: String(error?.message ?? error) };
  const call = (side: "export" | "import", iface: string, name: string, target: any, run: Function, args: unknown[]): unknown => {
    const entry: GuestTraceCallV1 = { seq: seq++, side, interface: iface, function: name, args: args.map(guestTraceValue), outcome: { pending: true } };
    if (calls.length < maximumCalls) calls.push(entry); else truncated = true;
    let value: any;
    try { value = run.apply(target, args); } catch (error) { entry.outcome = failure(error); throw error; }
    if (value !== null && typeof value === "object" && typeof value.then === "function") return value.then((settled: unknown) => { entry.outcome = { ok: guestTraceValue(settled) }; return settled; }, (error: unknown) => { entry.outcome = failure(error); throw error; });
    entry.outcome = { ok: guestTraceValue(value) };
    return value;
  };
  const wrap = (side: "export" | "import", iface: string, target: any): any => {
    const wrapped: Record<string, unknown> = {};
    for (const [name, member] of Object.entries(target)) wrapped[name] = typeof member === "function" && !name.startsWith("__") ? (...args: unknown[]) => call(side, iface, name, target, member, args) : member;
    return wrapped;
  };
  return {
    exports: (instance: any) => Object.fromEntries(Object.entries(instance).map(([iface, member]) => [iface, member !== null && typeof member === "object" ? wrap("export", iface, member) : member])) as any,
    host: (shim: any) => wrap("import", "host", shim),
    take: () => ({ schema: "semio.plugin.guest-trace/v1", actorId: header.actorId, activationGeneration: { $int: header.activationGeneration.toString() }, component: header.component, wasmSha256: header.wasmSha256, truncated, calls: calls.map((entry) => ({ ...entry })) }),
  };
}

/** 🔁️ Reads one projected value back into its jco shape (the inverse of {@link guestTraceValue} for every value it emits). */
export function reviveGuestTraceValue(value: GuestTraceValueV1): unknown {
  if (value === null || typeof value !== "object") return value;
  if (Array.isArray(value)) return value.map(reviveGuestTraceValue);
  const fields = value as { readonly [key: string]: GuestTraceValueV1 };
  if (typeof fields.$int === "string") return BigInt(fields.$int);
  if (typeof fields.$bytes === "string") return Uint8Array.from(atob(fields.$bytes), (character) => character.charCodeAt(0));
  if (fields.$none === true) return undefined;
  if (typeof fields.$float === "string") return Number(fields.$float);
  return Object.fromEntries(Object.entries(fields).map(([key, field]) => [key, reviveGuestTraceValue(field)]));
}
