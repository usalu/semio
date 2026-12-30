export function execute(c) {
  const received = Array(c.frames.length).fill(0);
  let valid = !c.wrongScope;
  for (const [ordinal, offset, count, size] of c.chunks) {
    if (!Number.isInteger(ordinal) || ordinal < 0 || ordinal >= c.frames.length || offset !== received[ordinal] || size !== c.frames[ordinal] || count <= 0 || offset + count > size) { valid = false; break; }
    received[ordinal] += count;
  }
  if (!valid) return { ingress: 'reject', pages: [], ack: 'none' };
  if (c.cancel) return { ingress: 'cancelled', pages: [], ack: c.retired ? 'ok' : 'reject' };
  if (c.total !== c.frames.reduce((a, b) => a + b, 0) || received.some((n, i) => n !== c.frames[i])) return { ingress: 'reject', pages: [], ack: 'none' };
  const pages = [];
  for (let i = 0; i < c.matches.length; i += c.page) pages.push(c.matches.slice(i, i + c.page));
  if (!pages.length) pages.push([]);
  return { ingress: 'ready', pages, ack: c.staleAtAck ? 'reject' : 'ok' };
}
