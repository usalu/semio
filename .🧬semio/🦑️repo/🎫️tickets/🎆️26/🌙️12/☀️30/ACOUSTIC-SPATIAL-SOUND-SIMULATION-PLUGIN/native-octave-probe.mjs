import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm } from "node:fs/promises";
import { createRequire } from "node:module";
import { spawnSync } from "node:child_process";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const { fft } = createRequire(import.meta.url)("mathjs");
const ticket = dirname(fileURLToPath(import.meta.url));
const fixture = JSON.parse(await readFile(join(ticket, "octave-audio.fixture.json"), "utf8"));
const source = resolve(process.argv[2]);
const rustc = process.argv[3] ?? "rustc";
const generated = join(ticket, "🗑️generated");
await mkdir(generated, { recursive: true });
const staging = await mkdtemp(join(generated, "octave-"));

function run(command, args) {
  const result = spawnSync(command, args, { maxBuffer: 8 * 1024 * 1024 });
  if (result.status !== 0) throw new Error(result.error?.message ?? result.stderr.toString());
  return result;
}

function readStereo(file) {
  assert.equal(file.toString("ascii", 0, 4), "RIFF");
  assert.equal(file.toString("ascii", 8, 12), "WAVE");
  assert.equal(file.readUInt16LE(22), 2);
  assert.equal(file.readUInt32LE(24), fixture.sampleRate);
  assert.equal(file.readUInt16LE(34), 16);
  assert.equal(file.readUInt32LE(40), fixture.durationSeconds * fixture.sampleRate * 4);
  return file;
}

function octaveBalance(wet, reference, { startFrame, endFrame }, channel) {
  const length = endFrame - startFrame;
  const padded = 2 ** Math.ceil(Math.log2(length));
  const spectrum = fft(Array.from({ length: padded }, (_, index) => {
    if (index >= length) return 0;
    const byte = 44 + (startFrame + index) * 4 + channel * 2;
    const window = 0.5 - 0.5 * Math.cos(2 * Math.PI * index / (length - 1));
    return (wet.readInt16LE(byte) - reference.readInt16LE(byte)) * window;
  }));
  const [low, high] = fixture.frequencyHz.map((centre) => {
    const min = Math.max(1, Math.ceil(centre / Math.SQRT2 * padded / fixture.sampleRate));
    const max = Math.min(padded / 2, Math.floor(centre * Math.SQRT2 * padded / fixture.sampleRate));
    return spectrum.slice(min, max + 1).reduce((sum, bin) => sum + bin.re ** 2 + bin.im ** 2, 0);
  });
  assert.ok(low > 0 && high > 0);
  return 10 * Math.log10(low / high);
}

try {
  const library = join(staging, "libsemio_acoustic_simulation.rlib");
  run(rustc, ["--edition=2024", "-O", "--crate-name", "semio_acoustic_simulation", "--crate-type=rlib", source, "-o", library]);
  const executable = join(staging, process.platform === "win32" ? "room.exe" : "room");
  run(rustc, ["--edition=2024", "-O", "--extern", `semio_acoustic_simulation=${library}`,
    join(ticket, "native-octave-fixture.rs"), "-o", executable]);
  const render = (freq) => {
    const runResult = run(executable, [fixture.referenceAbsorption, fixture.reflectingAbsorption, freq, fixture.durationSeconds].map(String));
    console.log(JSON.stringify(JSON.parse(runResult.stderr.toString())));
    return readStereo(runResult.stdout);
  };
  const reference = render(0);
  const [low, high] = fixture.frequencyHz.map(render);
  for (const window of fixture.windows) {
    for (const channel of [0, 1]) {
      const contrast = octaveBalance(low, reference, window, channel) - octaveBalance(high, reference, window, channel);
      assert.ok(contrast >= fixture.minimumContrastDb, `${window.id} ear ${channel}: ${contrast} dB`);
      console.log(JSON.stringify({ window: window.id, ear: channel, contrastDb: contrast }));
    }
  }
} finally {
  await rm(staging, { recursive: true, force: true });
}
