import { createServer } from 'node:http';
import { readFile, realpath } from 'node:fs/promises';
import { createHash } from 'node:crypto';
import { extname, resolve, sep } from 'node:path';

const digest = value => createHash('sha256').update(value).digest('hex');
const types = { '.html': 'text/html; charset=utf-8', '.js': 'text/javascript; charset=utf-8', '.mjs': 'text/javascript; charset=utf-8', '.css': 'text/css; charset=utf-8', '.json': 'application/json; charset=utf-8', '.wasm': 'application/wasm', '.svg': 'image/svg+xml', '.woff': 'font/woff', '.woff2': 'font/woff2', '.png': 'image/png', '.ico': 'image/x-icon' };
const validPath = value => typeof value === 'string' && value.startsWith('/poc/') && !value.includes('?') && !value.includes('#') && !value.includes('%') && !value.split('/').some(part => part === '.' || part === '..');

export async function startPreviewLifecycleServerV1({ root, artifacts }) {
  const roots = { root: await realpath(root), A: await realpath(artifacts.A), B: await realpath(artifacts.B) };
  let selected = 'A';
  const faults = new Map(), receipts = [], pending = new Set();
  const key = (build, path) => build + '\0' + path;
  const server = createServer(async (req, res) => {
    const ordinal = receipts.length + 1;
    const receipt = { ordinal, method: req.method, path: null, query: '', build: null, status: null, bytes: 0, sha256: null, originalSha256: null, fault: null };
    receipts.push(receipt);
    let body = Buffer.alloc(0), status = 200, type = 'application/octet-stream';
    try {
      const url = new URL(req.url, 'http://localhost');
      const path = decodeURIComponent(url.pathname);
      receipt.path = path;
      receipt.query = url.search;
      if (path.includes('\0') || path.includes('\\') || path.split('/').some(part => part === '.' || part === '..')) throw new Error('invalid path');
      const build = path.startsWith('/poc/') ? selected : null;
      receipt.build = build;
      const base = roots[build || 'root'];
      const relative = build ? path.slice(5) : path.slice(1);
      const target = resolve(base, relative || 'index.html');
      if (target !== base && !target.startsWith(base + sep)) throw new Error('invalid path');
      if (req.method !== 'GET' && req.method !== 'HEAD') { status = 405; body = Buffer.from('Method not allowed'); }
      else {
        const fault = build ? faults.get(key(build, path)) : null;
        receipt.fault = fault?.kind || null;
        if (fault?.kind === 'delay') await new Promise(resolve => {
          let timer;
          const done = () => { clearTimeout(timer); pending.delete(done); resolve(); };
          pending.add(done);
          timer = setTimeout(done, fault.timeoutMs);
          res.once('close', done);
        });
        if (fault?.kind === 'status') { status = fault.status; body = Buffer.from('Controlled failure'); }
        else {
          const actual = await realpath(target);
          if (actual !== base && !actual.startsWith(base + sep)) throw new Error('invalid path');
          body = await readFile(actual);
          type = types[extname(actual).toLowerCase()] || type;
          if (fault?.kind === 'corrupt') {
            receipt.originalSha256 = digest(body);
            body = Buffer.from(body);
            if (body.length) body[0] ^= 1;
            else body = Buffer.from([1]);
          }
        }
      }
    } catch (error) {
      status = error?.code === 'ENOENT' || error?.code === 'EISDIR' ? 404 : 400;
      body = Buffer.from(status === 404 ? 'Not found' : 'Invalid request');
    }
    Object.assign(receipt, { status, bytes: body.length, sha256: digest(body) });
    res.writeHead(status, { 'cache-control': 'no-store', 'content-type': type, 'content-length': body.length });
    res.end(req.method === 'HEAD' ? undefined : body);
  });
  await new Promise((ok, fail) => { server.once('error', fail); server.listen(0, '127.0.0.1', ok); });
  return {
    origin: 'http://127.0.0.1:' + server.address().port,
    select(build) { if (build !== 'A' && build !== 'B') throw new TypeError('Unknown build'); selected = build; },
    setFault(fault) {
      if ((fault.build !== 'A' && fault.build !== 'B') || !validPath(fault.path) || !['status', 'corrupt', 'delay'].includes(fault.kind) || (fault.kind === 'status' && (!Number.isInteger(fault.status) || fault.status < 400 || fault.status > 599)) || (fault.kind === 'delay' && (!Number.isInteger(fault.timeoutMs) || fault.timeoutMs < 1 || fault.timeoutMs > 30000))) throw new TypeError('Invalid fault');
      faults.set(key(fault.build, fault.path), { kind: fault.kind, status: fault.status, timeoutMs: fault.timeoutMs });
    },
    clearFault(build, path) { faults.delete(key(build, path)); },
    releaseDelayed() { for (const release of [...pending]) release(); },
    hits() { return receipts.map(receipt => ({ ...receipt })); },
    close() { for (const release of [...pending]) release(); return new Promise((ok, fail) => server.close(error => error ? fail(error) : ok())); },
  };
}
