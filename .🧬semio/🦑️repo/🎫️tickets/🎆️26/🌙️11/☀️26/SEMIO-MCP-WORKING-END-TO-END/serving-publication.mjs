const prefix = "[semio-os-mcp] serving-publication ";

export function readServingPublication(line) {
  if (line.length > 160 || !line.startsWith(prefix)) return;
  const body = line.slice(prefix.length);
  let value;
  try { value = JSON.parse(body); } catch { return; }
  if (value?.version !== 1 || typeof value.digest !== "string" || !/^[0-9a-f]{64}$/.test(value.digest)
    || !Number.isSafeInteger(value.bytes) || value.bytes <= 0) return;
  const receipt = { version: 1, digest: value.digest, bytes: value.bytes };
  if (JSON.stringify(receipt) === body) return receipt;
}
