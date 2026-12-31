const descriptorFile = "🔣️.json";
const bridgeFile = "🌉️bridge.js";

function extensionFiles(extension) {
  return [descriptorFile, bridgeFile, ...(extension.file ? [extension.file] : [])];
}

/** 📬️ Actual successful module responses attributable to one extension in the selected release. */
export function cadExtensionActivationRoutes(responses, origin, release, extension) {
  const prefix = "/r/" + release + "/🧩️extension-modules/" + extension.directory + "/";
  const files = new Set(extensionFiles(extension).map(file => prefix + file));
  const matched = new Set();
  for (const response of responses) {
    if (response.method !== "GET" || response.status < 200 || response.status >= 300) continue;
    if (!URL.canParse(response.url)) continue;
    const url = new URL(response.url);
    if (url.origin !== origin) continue;
    let path;
    try { path = decodeURIComponent(url.pathname); }
    catch { continue; }
    if (files.has(path)) matched.add(path);
  }
  return [...matched];
}

/** 🧬️ Instantiates a packed extension with the real actor host and checks its native descriptor. */
export async function proveCadExtensionFactory({ moduleUrl, channel }) {
  const relative = name => new URL(name, moduleUrl).href;
  const hostKey = "./🟨️.js";
  const signal = AbortSignal.timeout(60000);
  const [bridge, factory, host, descriptor] = await Promise.all([
    import(relative("./🌉️bridge.js")),
    import(moduleUrl),
    import(relative(hostKey)),
    fetch(relative("./🛂️.descriptor.semio"), { signal }),
  ]);
  if (typeof bridge.createActorApi !== "function" || typeof factory.instantiate !== "function" ||
      typeof host.createActorHost !== "function" || !descriptor.ok) throw Error("Incomplete extension factory");
  const compile = async name => {
    try {
      const requested = fetch(relative(name), { signal });
      if (!name.endsWith(".wasm.gz.bin")) return await WebAssembly.compileStreaming(requested);
      const response = await requested;
      if (!response.ok || !response.body) throw Error(`Core response ${response.status}`);
      const decoded = response.body.pipeThrough(new DecompressionStream("gzip"));
      return await WebAssembly.compileStreaming(new Response(decoded, { headers: { "Content-Type": "application/wasm" } }));
    } catch (error) {
      throw Error(`Cannot compile extension core ${name}`, { cause: error });
    }
  };
  const component = await factory.instantiate(compile, { ...factory.wasiImports, [hostKey]: host.createActorHost("describe-probe", 1n) });
  const guestChannel = Number(await component.reactor.channelVersion());
  if (!Number.isSafeInteger(channel) || channel < 1 || guestChannel !== channel) throw Error("Extension channel differs from the packed descriptor");
  const grant = { maximumItems: 1n << 20n, maximumCopyBytes: 64n << 20n, maximumCapacityBytes: 64n << 20n, maximumReleaseBytes: 64n << 20n, maximumDepth: 64n };
  const fuel = 1n << 24n;
  const deadlineUs = 1n << 52n;
  component.reactor.stageActorContextBudget({
    input: { operation: 1n, generation: 1n, epoch: 1n, work: { clockBinding: 1n, absoluteDeadlineUs: deadlineUs, fuel }, grant },
    retainedPolicy: grant, fuel, deadlineUs, cancelled: false,
  });
  const bytes = await component.describe.describe();
  const packed = new Uint8Array(await descriptor.arrayBuffer());
  if (!(bytes instanceof Uint8Array) || bytes.length === 0 || bytes.length > 8 * 1024 * 1024 ||
      bytes.length !== packed.length || bytes.some((byte, index) => byte !== packed[index])) {
    throw Error("Extension descriptor differs from the native guest result");
  }
  return { channel: guestChannel, descriptorBytes: bytes.length };
}


/** 🛑 Reports observed browser failures and refuses a strict runtime verdict after printing them. */
export function reportCadExtensionRuntime(report, errors, strict, write = console.log) {
  write(JSON.stringify({...report, errorCount: errors.length, errors: errors.slice(0, 20)}, null, 2));
  if (strict && errors.length) {
    throw Error(`CAD extension runtime reported ${errors.length} page or console error(s)`);
  }
}
