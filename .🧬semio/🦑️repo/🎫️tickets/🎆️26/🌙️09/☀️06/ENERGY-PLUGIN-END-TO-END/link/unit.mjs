/** 🔬️ Runs the `unit` export of a core module whose system imports answer zero. */
import {readFileSync} from "node:fs";
const module = new WebAssembly.Module(readFileSync(process.argv[2])), imports = {};
let memory;
for (const {module: owner, name, kind} of WebAssembly.Module.imports(module)) if (kind === "function") (imports[owner] ??= {})[name] = () => 0;
imports.test = {say: (at, length) => console.log(new TextDecoder().decode(new Uint8Array(memory.buffer, at, length))), now: () => performance.now()};
for (const [owner, table] of Object.entries(imports)) if (owner.includes("random")) for (const name of Object.keys(table)) if (/u64/u.test(name)) table[name] = () => 7n;
for (const {module: owner, name} of WebAssembly.Module.imports(module)) if (/now|resolution/u.test(name) && owner !== "test") imports[owner][name] = () => 0n;
const instance = new WebAssembly.Instance(module, imports);
memory = instance.exports.memory;
instance.exports._initialize?.();
instance.exports.unit();
