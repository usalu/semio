import { chunk, groupBy, isEqual, range, sum, sumBy } from '../../../../../../../node_modules/lodash-es/lodash.js';
export function execute(c) {
  const groups = groupBy(c.chunks, row => row[0]);
  const bad = c.wrongScope || c.chunks.some(([n, offset, count, size]) => n < 0 || n >= c.frames.length || count <= 0 || size !== c.frames[n] || offset + count > size) || Object.entries(groups).some(([, entries]) => !isEqual(entries.map(row => row[1]), entries.map((_, i) => sumBy(entries.slice(0, i), row => row[2]))));
  if (bad) return { ingress: 'reject', pages: [], ack: 'none' };
  if (c.cancel) return { ingress: 'cancelled', pages: [], ack: c.retired ? 'ok' : 'reject' };
  if (sum(c.frames) !== c.total || range(c.frames.length).some(n => sumBy(groups[n] || [], row => row[2]) !== c.frames[n])) return { ingress: 'reject', pages: [], ack: 'none' };
  return { ingress: 'ready', pages: c.matches.length ? chunk(c.matches, c.page) : [[]], ack: c.staleAtAck ? 'reject' : 'ok' };
}
