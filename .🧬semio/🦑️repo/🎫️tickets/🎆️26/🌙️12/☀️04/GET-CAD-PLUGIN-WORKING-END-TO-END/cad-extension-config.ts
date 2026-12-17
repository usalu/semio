import { resolve } from "node:path";
import { mergeConfig } from "vite";
const root = process.cwd();
const config = await import(resolve(root, `✏️s/🔌️plugins/📐️cad/🧩️extensions/${process.env.CAD_EXTENSION}/🧪️tests/🎚️config/🟦️.ts`));
export default mergeConfig(config.default, { resolve: { alias: [{ find: /^@semio-tech\/s-spatial-kernel-semio-session$/, replacement: resolve(root, ".cache/b/p/m/browser/prototype/wasm-packages/b88deb63a8471aab27f84be5/semio_session.js") }] } });
