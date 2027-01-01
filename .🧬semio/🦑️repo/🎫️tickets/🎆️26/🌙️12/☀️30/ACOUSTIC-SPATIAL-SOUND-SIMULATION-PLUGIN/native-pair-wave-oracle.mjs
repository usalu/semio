import { mkdir, mkdtemp, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const engine = resolve("✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🧮️simulation/📦️packages/🦀️rust/src/lib.rs");
const room = "✏️s/🔌️plugins/🔊️acoustic/🔨️modules/🚪️room/🎧️room-playback-media.rs";
const native = await Bun.file(room).text();
const layout = native.match(/pub struct WavCursor \{[^}]+\}\s+pub struct ImpulseState\(ImpulseCursor\);/)?.[0];
if (!layout) throw new Error("Cannot locate the retained WAV cursor declarations");
const ticket = dirname(fileURLToPath(import.meta.url));
const generated = join(ticket, "🗑️generated");
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "pair-wave-"));
try {
  const source = join(folder, "render.rs");
  const runner = join(folder, process.platform === "win32" ? "render.exe" : "render");
  const outputs = ["left.wav", "right.wav"].map(name => join(folder, name));
  await writeFile(source, `#[path=${JSON.stringify(engine)}] mod acoustic;
pub use acoustic::*;
use impulse::ImpulseCursor;
${layout}
fn main() {
    let inline = std::mem::size_of::<WavCursor>();
    let backing = std::mem::size_of::<ImpulseState>();
    assert!(2 * inline + 512 <= 4096 && (4097..=65536).contains(&backing));
    println!("WAV cursor layout: {inline} inline bytes, {backing} retained bytes");
    let mut scene = default_scene();
    scene.sources[0].position.x = 2.0;
    scene.receivers[0].position.x = 4.0;
    let mut second = scene.sources[0].clone();
    second.id = "source-2".into();
    second.position.x = 6.0;
    scene.sources.push(second);
    for (source, output) in std::env::args_os().skip(1).enumerate() {
        let options = impulse::ImpulseOptions { duration_seconds: 2.0, include_late: true };
        let mut retained = WavCursor { source, listener: 0, impulse: Vec::new() };
        retained.impulse.try_reserve_exact(1).unwrap();
        let data = retained.impulse.as_ptr();
        retained.impulse.push(ImpulseState(ImpulseCursor::new(&scene, &scene.sources[retained.source].id, &scene.receivers[retained.listener].id, &options).unwrap()));
        assert_eq!(data, retained.impulse.as_ptr());
        let ImpulseState(cursor) = &mut retained.impulse[0];
        let mut wav = vec![0;cursor.total_bytes()];
        let mut written = 0;
        loop {
            let progress = cursor.step_into(512, &mut wav[written..]).unwrap();
            written += progress.bytes_written;
            if progress.finished { break; }
        }
        assert_eq!(written, wav.len());
        std::fs::write(output,wav).unwrap();
    }
}`);
  const verify = `import struct, sys, wave
def energy(path):
    with wave.open(path, 'rb') as wav:
        assert wav.getparams()[:4] == (2, 2, 24000, 48000), wav.getparams()
        samples = list(struct.iter_unpack('<hh', wav.readframes(24)))
    return tuple(sum(frame[ear] ** 2 for frame in samples) for ear in range(2))
left = energy(sys.argv[1])
right = energy(sys.argv[2])
assert left != right
assert (left[0] - left[1]) * (right[0] - right[1]) < 0, (left, right)
print('Two sources on opposite sides reverse early interaural energy', left, right)`;
  for (const command of [
    ["rustup", "run", "nightly-2026-07-20", "rustc", "--edition=2021", source, "-o", runner],
    [runner, ...outputs],
    ["repo", "tools", "exec", "--light", "python", "--", "-c", verify, ...outputs],
  ]) {
    const child = Bun.spawn(command, { stdout: "inherit", stderr: "inherit" });
    if (await child.exited !== 0) throw new Error("Pair waveform check failed");
  }
} finally {
  await rm(folder, { recursive: true, force: true });
}
