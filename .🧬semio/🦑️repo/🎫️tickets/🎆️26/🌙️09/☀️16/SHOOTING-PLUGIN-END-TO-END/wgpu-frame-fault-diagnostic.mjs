import { readdir, readFile } from "node:fs/promises";
import { join } from "node:path";

const framework = "🧰️framework/🔨️modules";
const os = "🧰️framework/🛍️products/💻️os/🔨️modules";
const roots = [
  `${os}/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu`,
  `${framework}/🖱️ui/🎯️targets/🧊️wgpu`,
  `${framework}/🧵️job`,
  `${os}/🔌️plugin/⚛️reactor/🎟️context`,
];

async function collectLiterals(directory, literals) {
  for (const entry of await readdir(directory, { withFileTypes: true })) {
    const path = join(directory, entry.name);
    if (entry.isDirectory() && !entry.name.startsWith("🧪") && !entry.name.startsWith("📦")) {
      await collectLiterals(path, literals);
    } else if (entry.isFile() && entry.name.endsWith(".rs")) {
      const source = await readFile(path, "utf8");
      for (const [, value] of source.matchAll(/"([a-zA-Z][a-zA-Z0-9 ,._:/-]{20,200})"/gu)) {
        if (!value.includes(" ")) continue;
        const paths = literals.get(value) ?? new Set();
        paths.add(path);
        literals.set(value, paths);
      }
    }
  }
}

export async function installWgpuFrameFaultDiagnostic(page, report) {
  const literals = new Map();
  for (const root of roots) await collectLiterals(root, literals);
  await page.exposeBinding("reportWgpuOriginalFrameFault", (_source, payload) => {
    report({
      byteLength: payload.byteLength,
      matches: payload.matches.map(message => ({ message, paths: Array.from(literals.get(message) ?? []) })),
    });
  });
  await page.addInitScript((messages) => {
    const NativeWorker = globalThis.Worker;
    globalThis.Worker = new Proxy(NativeWorker, {
      construct(target, args, newTarget) {
        const worker = Reflect.construct(target, args, newTarget);
        if (args[1]?.name !== "semio-frame-worker") return worker;
        worker.addEventListener("message", ({ data }) => {
          const packet = data?.originalFailure;
          if (data?.kind !== "fault" || packet?.format !== "pack" || !(packet.bytes instanceof Uint8Array)) return;
          const body = new TextDecoder().decode(packet.bytes);
          const matches = messages.filter(message => body.includes(message));
          void globalThis.reportWgpuOriginalFrameFault({ byteLength: packet.bytes.length, matches });
        });
        return worker;
      },
    });
  }, Array.from(literals.keys()));
}
