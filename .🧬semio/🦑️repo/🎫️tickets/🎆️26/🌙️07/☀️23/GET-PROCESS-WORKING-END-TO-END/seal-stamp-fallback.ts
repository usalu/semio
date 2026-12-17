/** 🔏️ Fallback while the dependency image is broken: seals the current dependency stamp when node_modules is installed so staged repo commands skip `dependencies ensure`. */
import { currentDependencyStampV1, sealDependencyStampV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🗂️registry/🥾️provision/🧷️stamp/🟦️.ts";
const root = process.cwd(), key = currentDependencyStampV1(root);
if (!key) throw new Error("no stamp key derivable");
await sealDependencyStampV1(root, key.key);
console.log("sealed", key.key.slice(0, 12));
