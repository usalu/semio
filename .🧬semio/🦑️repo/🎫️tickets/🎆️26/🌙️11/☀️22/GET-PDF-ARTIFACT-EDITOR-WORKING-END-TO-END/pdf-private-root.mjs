import { basename, dirname, isAbsolute, join, resolve } from "node:path";

/** 🔒️ Limits a prototype root to one canonical child of the ticket's generated directory. */
export function privatePdfRoot(generated, requested) {
  const root = resolve(generated);
  if (!requested || !isAbsolute(requested) || requested !== resolve(requested) || dirname(requested) !== root || !/^[A-Za-z0-9][A-Za-z0-9-]*$/u.test(basename(requested))) throw new Error("A direct private PDF prototype root is required");
  return join(root, basename(requested));
}
