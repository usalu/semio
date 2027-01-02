import { resolve } from "node:path";

const { browserEntry } = await Bun.file("✏️s/🧑‍💻dev/🎭️variants/🧊️stdio-gltf/🧬️schema/🔣️.json").json() as { browserEntry: string };
const bundled = new Set<string>();
const result = await Bun.build({
  entrypoints: [resolve(browserEntry)],
  target: "browser",
  define: { "import.meta.env.VITE_SEMIO_PLUGIN": '"stdio-gltf"' },
  plugins: [{
    name: "glTF browser workspace import preflight",
    setup(builder) {
      builder.onResolve({ filter: /\.css$/u }, ({ path }) => ({ path, external: true }));
      builder.onResolve({ filter: /^(?![./]|@semio-tech\/)/u }, ({ path }) => ({ path, external: true }));
      builder.onLoad({ filter: /\.[cm]?[tj]sx?$/u }, ({ path }) => { bundled.add(path); });
    },
  }],
  throw: false,
});
const missing = result.logs.map(row => row.message);
const visited = [...bundled];
const ownerCount = (owner: string) => visited.filter(path => path.includes(owner)).length;
console.log(JSON.stringify({
  visitedSources: bundled.size,
  nodeGraph: ownerCount("🕸️NodeGraph"),
  flowTidy: ownerCount("🧹️flow-tidy"),
  wgpu: ownerCount("🎯️targets/🧊️wgpu"),
  missing,
  success: result.success,
}, null, 2));
process.exitCode = result.success ? 0 : 1;
