const mountPattern = /^\/[a-z0-9]+(?:-[a-z0-9]+)*\/$/u;
const badSegment = /[\u0000-\u001f\u007f<>:"\\|?*\/]/u;
const deviceName = /^(?:con|prn|aux|nul|com[1-9]|lpt[1-9])(?:\..*)?$/iu;

/** 🧭 Parses the paired Pages parent and one-segment mount while preserving other flags. */
export function parseNativeOriginArgsV1(args) {
  let pagesRoot = null, mount = null;
  const flags = [];
  for (const arg of args) {
    if (typeof arg !== "string") throw Error("Invalid origin option");
    if (arg === "--pages-root" || arg === "--mount") throw Error("Origin options require equals values");
    if (arg.startsWith("--pages-root=")) {
      if (pagesRoot !== null) throw Error("Duplicate Pages root");
      pagesRoot = arg.slice("--pages-root=".length);
      if (!pagesRoot || pagesRoot.includes("\0")) throw Error("Invalid Pages root");
    } else if (arg.startsWith("--mount=")) {
      if (mount !== null) throw Error("Duplicate mount");
      mount = arg.slice("--mount=".length);
      if (!mountPattern.test(mount)) throw Error("Invalid candidate mount");
    } else flags.push(arg);
  }
  if ((pagesRoot === null) !== (mount === null)) throw Error("Pages root and mount must be paired");
  return { pagesRoot, mount: mount ?? "/", flags };
}

/** 🛣️ Maps a raw URL pathname to one root and an undecoded-again portable relative file. */
export function resolveNativeOriginRequestV1({root, pagesRoot, mount}, pathname) {
  if (typeof root !== "string" || !root || root.includes("\0") ||
      !(pagesRoot === null || typeof pagesRoot === "string" && pagesRoot && !pagesRoot.includes("\0")) ||
      !(pagesRoot === null ? mount === "/" : mountPattern.test(mount))) throw Error("Invalid origin roots");
  if (typeof pathname !== "string" || !pathname.startsWith("/") || pathname.startsWith("//") ||
      pathname.includes("?") || pathname.includes("#")) throw Error("Invalid request pathname");
  const parts = pathname.slice(1).split("/");
  const trailing = parts.at(-1) === "";
  if (trailing) parts.pop();
  const decoded = parts.map(part => {
    let value;
    try { value = decodeURIComponent(part); } catch { throw Error("Invalid encoded pathname"); }
    if (!value || value === "." || value === ".." || value.toLowerCase() === ".git" ||
        badSegment.test(value) || deviceName.test(value) || /[. ]$/u.test(value)) throw Error("Unsafe request pathname");
    return value;
  });
  const segment = pagesRoot === null ? null : mount.slice(1, -1);
  const stage = pagesRoot === null || decoded[0] === segment && (decoded.length > 1 || trailing);
  const selected = stage && pagesRoot !== null ? decoded.slice(1) : decoded;
  const file = [...selected, ...(trailing || selected.length === 0 ? ["index.html"] : [])].join("/");
  return {directory: stage ? root : pagesRoot, file, componentScope: stage ? "stage" : "parent"};
}
