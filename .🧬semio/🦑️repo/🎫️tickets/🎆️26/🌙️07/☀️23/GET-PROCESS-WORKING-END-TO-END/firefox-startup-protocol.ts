/** 🧭 Requires a successful BiDi response before starting a browser scenario. */
export async function firefoxStartupCommandV1(
  send: (method: string, params: object) => Promise<unknown>, phase: string, method: string, params: object,
): Promise<{ result: Record<string, unknown> }> {
  const response = await send(method, params);
  if (!response || typeof response !== "object") throw new Error(`${phase}: missing BiDi response`);
  const row = response as { type?: unknown; error?: unknown; message?: unknown; result?: unknown };
  if (row.type === "error" || row.error) throw new Error(`${phase}: ${String(row.message ?? row.error ?? "BiDi error")}`);
  if (row.type !== "success" || !row.result || typeof row.result !== "object" || Array.isArray(row.result)) throw new Error(`${phase}: invalid BiDi result`);
  return row as { result: Record<string, unknown> };
}
