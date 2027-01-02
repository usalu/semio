export function parseRange(header, length) {
  const match = /^bytes=(\d*)-(\d*)$/iu.exec(header.trim());
  if (!match || !match[1] && !match[2]) return null;
  const first = match[1] ? Number(match[1]) : null, last = match[2] ? Number(match[2]) : null;
  if (first !== null && last !== null && last < first) return null;
  if (!length || first !== null && first >= length || first === null && last === 0) return { unsatisfiable: true };
  const start = first === null ? Math.max(0, length - last) : first;
  return { start, end: first === null || last === null ? length - 1 : Math.min(last, length - 1) };
}

export const maximumPagesAssetBytes = 100_000_000;

export function declaredResponseLength(response) {
  const length = response.headers.get("content-length");
  return length !== null && /^\d+$/u.test(length) && Number.isSafeInteger(Number(length)) ? Number(length) : null;
}

export async function responseLength(response) {
  const length = declaredResponseLength(response);
  if (length !== null) return length;
  if (!response.body) return 0;
  let total = 0; const reader = response.body.getReader();
  try { for (;;) { const { value, done } = await reader.read(); if (done) return total; total += value.byteLength; if (!Number.isSafeInteger(total)) throw new Error("Response too large"); } }
  finally { reader.releaseLock(); }
}

export function rangeResponse(response, range, length) {
  const headers = new Headers(response.headers);
  headers.set("accept-ranges", "bytes");
  if (range.unsatisfiable) { response.body?.cancel().catch(() => {}); headers.set("content-range", `bytes */${length}`); headers.set("content-length", "0"); return new Response(null, { status: 416, headers }); }
  const { start, end } = range;
  headers.set("content-range", `bytes ${start}-${end}/${length}`); headers.set("content-length", String(end - start + 1));
  const reader = response.body.getReader(); let offset = 0;
  const body = new ReadableStream({
    async pull(controller) {
      try {
        while (offset <= end) {
          const { value, done } = await reader.read();
          if (done) return controller.error(new Error("Cached response ended early"));
          const from = Math.max(0, start - offset), to = Math.min(value.byteLength, end + 1 - offset); offset += value.byteLength;
          if (to > from) controller.enqueue(value.subarray(from, to));
          if (offset > end) { await reader.cancel(); controller.close(); return; }
          if (to > from) return;
        }
      } catch (error) { controller.error(error); }
    },
    cancel(reason) { return reader.cancel(reason); },
  });
  return new Response(body, { status: 206, headers });
}
