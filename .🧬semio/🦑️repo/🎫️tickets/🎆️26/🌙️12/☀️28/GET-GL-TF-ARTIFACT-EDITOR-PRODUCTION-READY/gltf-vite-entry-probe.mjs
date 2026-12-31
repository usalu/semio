import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { build, normalizePath } from "vite";

const workspace = resolve(".");
const contribution = "✏️s/🧑‍💻dev/🎭️variants/🧊️stdio-gltf/🧬️schema/🔣️.json";
const { browserEntry } = JSON.parse(await readFile(resolve(workspace, contribution), "utf8"));
const source = normalizePath(resolve(workspace, browserEntry));
const expected = await readFile(source, "utf8");
const escape = (value) => value.replaceAll("&", "&amp;").replaceAll('"', "&quot;");
const address = "/@fs/" + source;
const generated = fileURLToPath(new URL("./🗑️generated/", import.meta.url));
await mkdir(generated, { recursive: true });
const folder = await mkdtemp(join(generated, "ve-"));
const index = join(folder, "index.html");
const observed = [];
try {
  await writeFile(index, `<!doctype html><html><body><script type="module" src="${escape(address)}"></script></body></html>`);
  await build({
    root: workspace,
    configFile: false,
    logLevel: "silent",
    define: { "import.meta.env.VITE_SEMIO_PLUGIN": JSON.stringify("stdio-gltf") },
    plugins: [{
      name: "observe-selected-gltf-entry",
      enforce: "pre",
      transform(code, id) {
        if (normalizePath(id) === source) observed.push({ id, code });
        return null;
      },
    }],
    build: {
      write: false,
      minify: false,
      target: "esnext",
      rollupOptions: {
        input: index,
        external: (_id, importer) => importer !== undefined && normalizePath(importer) === source,
      },
    },
  });
  assert.equal(observed.length, 1);
  assert.equal(observed[0].code, expected);
  assert.equal(dirname(normalizePath(observed[0].id)), dirname(source));
  console.log(`Vite transformed the exact contribution entry ${browserEntry} from its configured /@fs address.`);
} finally {
  await rm(folder, { recursive: true, force: true });
}
