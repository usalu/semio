/** 🧭️ Resolves the canvas diagnostic entry without combining receipt and external origin modes. */
export function canvasOptionsV1(args: string[]) {
  const flags = new Map(args.filter(a => a.startsWith("--")).map(a => { const at = a.indexOf("="); return at < 0 ? [a.slice(2), ""] : [a.slice(2, at), a.slice(at + 1)]; }));
  const addresses = args.filter(a => !a.startsWith("--"));
  const candidate = flags.get("candidate");
  const self = flags.has("self-test");
  if (addresses.length > 1 || (flags.has("candidate") && !candidate) || Number(!!candidate) + Number(!!addresses.length) + Number(self) !== 1) throw Error("Give exactly one candidate, local origin, or --self-test");
  return { flags, candidate, address: addresses[0], channel: flags.get("browser-channel") || undefined, mode: candidate ? "candidate" : self ? "self-test" : "origin" };
}

/** 🎨️ Uses the acceptance browser GPU options on each host platform. */
export function canvasGpuArgsV1(platform: string): string[] {
  return ["--enable-unsafe-webgpu", "--enable-gpu", ...(platform === "darwin" ? ["--use-angle=metal"] : [])];
}
