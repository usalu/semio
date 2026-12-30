import { expect, test } from 'bun:test';
import { createConnection } from 'node:net';
import { readFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = resolve(fileURLToPath(new URL('.', import.meta.url)), '../../../../../../..');
const admission = resolve(root, '🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission');
const { startAdmissionBrokerV1, unitKeyV1 } = await import(pathToFileURL(resolve(admission, '🟦️.ts')).href);
const fixture = JSON.parse(await readFile(resolve(admission, '🧪️tests/🧫️fixtures/🔣️.json'), 'utf8'));
const base = fixture.requests.valid[0], MiB = 1 << 20;
const pass = { id: 'wasm-release-00', profile: 'release', target: 'host' };
const unit = (crate: string, pid: number) => ({ ...base, crate, package: crate, crateTypes: ['lib'], target: 'host', externs: [], pid });
const observations = new Map(['first', 'second'].map(crate => {
  const key = unitKeyV1(unit(crate, 1), pass.profile);
  return [key, [{ v: 1, key, peakRssBytes: 256 * MiB, peakChargedBytes: 256 * MiB, pressured: false, outputBytes: 0, wallMs: 1000, cpuMs: 1000, remainingMs: 0, atMs: 1, lines: 0 }]];
}));

test('simultaneous same-parent overhead requests issue duplicate bookings before timeout', async () => {
  const asks: number[] = [], finish: (() => void)[] = [];
  const growth = {
    local: () => ({ origin: 'fixture', totalMegabytes: 16384, floorMegabytes: 2048, interactiveReserveMegabytes: 2048, budgetBasisPoints: 9000, availableMegabytes: 2100 }),
    fleet: () => [],
    acquire: ({ extraMegabytes }: { extraMegabytes: number }) => new Promise(resolve => { asks.push(extraMegabytes); finish.push(() => resolve({ granted: false, reason: 'timeout' })); }),
  };
  const broker = await startAdmissionBrokerV1({ physicalBytes: 16384 * MiB, history: observations, parentMemoryAllowanceBytes: 768 * MiB, growth, available: () => undefined, warden: () => 'calm', cancels: () => [], growthPolicy: { overheadWaitMilliseconds: 2000 }, bounds: { growthGraceMilliseconds: 100 } });
  broker.registerPass(pass);
  broker.observe({ nonRustcBytes: 1041 * MiB, swapOutBytesPerSecond: null });
  const sockets = ['first', 'second'].map((name, i) => {
    const socket = createConnection(broker.endpoint);
    socket.on('error', () => {});
    socket.on('connect', () => socket.write(`${JSON.stringify(unit(name, i + 1))}\n`));
    return socket;
  });
  try {
    const deadline = Date.now() + 1500;
    while (asks.length < 2 && Date.now() < deadline) await new Promise(resolve => setTimeout(resolve, 10));
    expect(asks).toHaveLength(2);
    expect(asks[0]).toBeGreaterThan(0);
    expect(asks[1]).toBe(asks[0]);
  } finally {
    for (const complete of finish) complete();
    for (const socket of sockets) socket.destroy();
    await broker.close();
  }
});
