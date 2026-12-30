import { spawn } from 'node:child_process';
import { lstat, mkdtemp, mkdir, realpath, rm, writeFile } from 'node:fs/promises';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ticket = dirname(fileURLToPath(import.meta.url));
const root = resolve(ticket, '../../../../../../..');
const checkout = resolve(root, '..', 'tender.semio-tech.com');
const generated = join(ticket, '🗑️generated');
const baselinePath = join(generated, 'tender-pages-baseline.json');

export async function acceptance(io, { source, candidate, checkout, baseline, install }) {
  const receipt = join(candidate, '.static-site.json');
  const candidateCheck = [source, candidate, '--verified-preview', receipt, '--dry-run'];
  const targetCheck = [source, checkout, ...(baseline ? ['--baseline', baseline] : []), '--verified-preview', receipt];
  await io.publish(source, candidate);
  await io.publish(...candidateCheck);
  const origin = await io.start(candidate);
  try { await io.smoke(origin); } finally { await io.stop(); }
  await io.publish(...candidateCheck);
  await io.publish(...targetCheck, '--dry-run');
  if (install) await io.publish(...targetCheck);
}

async function exists(path) {
  try { return await lstat(path); } catch (error) { if (error.code === 'ENOENT') return null; throw error; }
}

async function main(args) {
  if (args.length < 1 || args.length > 2 || (args[1] && args[1] !== '--install') || args[0].startsWith('-')) throw Error('Usage: accept-native-pages.mjs <qualified-distribution> [--install]');
  const source = await realpath(resolve(args[0]));
  if (!(await lstat(source)).isDirectory()) throw Error('Distribution must be a directory');
  if (await realpath(checkout) !== checkout || !(await lstat(checkout)).isDirectory()) throw Error('Expected the exact Pages checkout');
  await mkdir(generated, { recursive: true });
  let baseline, active, server, interrupted = false;
  const cancel = () => { interrupted = true; active?.kill('SIGINT'); server?.kill('SIGINT'); process.exitCode = 130; };
  process.once('SIGINT', cancel); process.once('SIGTERM', cancel);
  const run = async (...argv) => {
    if (interrupted) throw Error('Acceptance cancelled');
    const child = spawn('repo', argv, { cwd: root, stdio: 'inherit' });
    active = child;
    let code, signal;
    try { [code, signal] = await new Promise((ok, fail) => { child.once('error', fail); child.once('exit', (code, signal) => ok([code, signal])); }); } finally { active = null; }
    if (interrupted) throw Error('Acceptance cancelled');
    if (code !== 0) throw Error(`repo ${argv[0]} failed (${signal || code})`);
  };
  if (!await exists(join(checkout, '.static-site.json'))) {
    await run('tools', 'exec', '--light', 'node', '--', join(ticket, 'create-pages-baseline.mjs'));
    if (!await exists(baselinePath)) await run('tools', 'exec', '--light', 'node', '--', join(ticket, 'create-pages-baseline.mjs'), '--write');
    const facts = await lstat(baselinePath);
    if (!facts.isFile() || facts.isSymbolicLink()) throw Error('Baseline must be a regular file');
    baseline = baselinePath;
  }
  const candidate = await mkdtemp(join(generated, 'tender-accept-'));
  const stop = async () => {
    if (!server || server.exitCode !== null || server.signalCode !== null) return;
    const stopped = new Promise(ok => server.once('exit', ok));
    server.kill('SIGINT');
    const timer = setTimeout(() => server.kill('SIGKILL'), 5000);
    try { await stopped; } finally { clearTimeout(timer); }
  };
  try {
    await writeFile(join(candidate, '.git'), 'disposable acceptance candidate\n', { flag: 'wx' });
    await writeFile(join(candidate, 'CNAME'), 'tender.semio-tech.com\n', { flag: 'wx' });
    await writeFile(join(candidate, 'README.md'), 'Disposable acceptance candidate.\n', { flag: 'wx' });
    const io = {
      publish: (...argv) => run('dev', 'static-site', 'tender', ...argv),
      start: async () => {
        if (interrupted) throw Error('Acceptance cancelled');
        server = spawn('repo', ['dev', 'static-site', 'serve', candidate, '0'], { cwd: root, stdio: ['ignore', 'pipe', 'inherit'] });
        return await new Promise((ok, fail) => {
          let output = '';
          const timer = setTimeout(() => fail(Error('Candidate server did not start')), 60000);
          const done = (error, value) => { clearTimeout(timer); server.off('error', onError); server.off('exit', onExit); error ? fail(error) : ok(value); };
          const onError = error => done(error), onExit = () => done(Error('Candidate server exited before readiness'));
          server.once('error', onError); server.once('exit', onExit);
          const onData = chunk => {
            process.stdout.write(chunk); output += chunk.toString();
            const match = /Serving [^\n]* on (http:\/\/127\.0\.0\.1:\d+)/u.exec(output);
            if (match) { server.stdout.off('data', onData); server.stdout.pipe(process.stdout, { end: false }); done(null, `${match[1]}/`); }
          };
          server.stdout.on('data', onData);
        });
      },
      smoke: async origin => {
        await run('tools', 'exec', 'bun', '--', join(ticket, 'verify-integrated-pages.mjs'), origin);
        if (server.exitCode !== null || server.signalCode !== null) throw Error('Candidate server stopped during smoke');
      },
      stop,
    };
    await acceptance(io, { source, candidate, checkout, baseline, install: args[1] === '--install' });
    console.log(args[1] === '--install' ? 'Acceptance passed and Pages checkout installed.' : 'Acceptance and Pages dry-run passed; no Pages installation requested.');
  } finally { await stop(); await rm(candidate, { recursive: true, force: true }); process.removeListener('SIGINT', cancel); process.removeListener('SIGTERM', cancel); }
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) main(process.argv.slice(2)).catch(error => { console.error(error.message); if (process.exitCode !== 130) process.exitCode = 1; });
