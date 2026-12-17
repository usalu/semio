/** 🚫 Denies each exact local module root and its descendants. */
export function denyLocalModuleV1(path: string | undefined, roots: readonly string[]): boolean { return path !== undefined && roots.some(root => path === root || path.startsWith(root + "/")); }
