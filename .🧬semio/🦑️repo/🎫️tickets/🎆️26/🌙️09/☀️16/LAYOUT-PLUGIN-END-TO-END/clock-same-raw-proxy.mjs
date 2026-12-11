import { strict as assert } from 'node:assert';
import { createHash } from 'node:crypto';
import { createServer, request } from 'node:http';

const digest = value => createHash('sha256').update(value).digest('hex');
export function createDiagnosticProxy({ upstream, proof, replacements }) {
  const target = new URL(upstream);
  assert.equal(target.protocol, 'http:'); assert.equal(target.hostname, '127.0.0.1');
  for (const [path, value] of Object.entries(replacements)) {
    assert.ok(Object.hasOwn(proof, path));
    assert.equal(digest(value.bytes), value.sha256);
  }
  let mode = 'standard', active = 0, events = [], failures = [];
  const server = createServer((req, res) => {
    if (req.method !== 'GET' || !req.url?.startsWith('/') || req.url.startsWith('//')) { res.writeHead(405).end(); failures.push('non-GET request'); return; }
    const path = new URL(req.url, 'http://127.0.0.1').pathname;
    active++;
    const upstreamRequest = request(new URL(req.url, target), { method: 'GET', headers: { ...req.headers, host: target.host, 'accept-encoding': 'identity' } }, upstreamResponse => {
      const hash = createHash('sha256'), chunks = [], replacement = mode === 'hybrid' && replacements[path];
      const buffered = Boolean(replacement);
      const headers = { ...upstreamResponse.headers };
      if (buffered) { delete headers['content-length']; delete headers['transfer-encoding']; delete headers.etag; delete headers['last-modified']; }
      else res.writeHead(upstreamResponse.statusCode, headers);
      upstreamResponse.on('data', chunk => { hash.update(chunk); if (buffered) chunks.push(chunk); else if (!res.write(chunk)) { upstreamResponse.pause(); res.once('drain', () => upstreamResponse.resume()); } });
      upstreamResponse.on('end', () => {
        const actual = hash.digest('hex');
        const ok = !proof[path] || (upstreamResponse.statusCode === 200 && actual === proof[path]);
        if (!ok) failures.push('upstream mismatch ' + path);
        const served = replacement && ok ? replacement.bytes : null;
        if (buffered) { if (!ok) res.writeHead(502).end(); else { res.writeHead(200, headers); res.end(served); } }
        else res.end();
        events.push({ path, status: upstreamResponse.statusCode, upstream: actual, served: served ? digest(served) : actual });
        active--;
      });
      upstreamResponse.on('error', error => { failures.push(String(error)); active--; res.destroy(error); });
    });
    upstreamRequest.on('error', error => { failures.push(String(error)); active--; if (!res.headersSent) res.writeHead(502).end(); else res.destroy(error); });
    upstreamRequest.end();
  });
  return { server, setMode(value) { assert.ok(value === 'standard' || value === 'hybrid'); assert.equal(active, 0); mode = value; }, reset() { assert.equal(active, 0); events = []; failures = []; }, snapshot() { assert.equal(active, 0); return { events: [...events], failures: [...failures] }; } };
}
