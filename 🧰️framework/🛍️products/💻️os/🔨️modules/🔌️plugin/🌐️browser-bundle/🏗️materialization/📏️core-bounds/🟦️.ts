/** 📏️ Reads the size and declared function count of every core module of a linked component and refuses, before the long transpile tail, a core no browser or optimizer takes. */
export type ComponentCoreExtentV1 = Readonly<{ bytes: number; functions: number }>;

/** 🌐️ The most functions a browser engine compiles in one module. @see https://webassembly.github.io/spec/js-api/#limits */
export const BROWSER_MAXIMUM_CORE_FUNCTIONS_V1 = 1_000_000;

function sections(bytes: Uint8Array, start: number, end: number): { id: number; from: number; to: number }[] {
  const rows: { id: number; from: number; to: number }[] = [];
  for (let at = start + 8; at < end; ) {
    const id = bytes[at]!, size = unsigned(bytes, at + 1);
    if (size.next + size.value > end) throw Error("Truncated WebAssembly section");
    rows.push({ id, from: size.next, to: size.next + size.value });
    at = size.next + size.value;
  }
  return rows;
}

function unsigned(bytes: Uint8Array, at: number): { value: number; next: number } {
  let value = 0, scale = 1;
  for (;;) {
    const byte = bytes[at++];
    if (byte === undefined) throw Error("Truncated WebAssembly integer");
    value += (byte & 127) * scale;
    if (byte < 128) return { value, next: at };
    scale *= 128;
  }
}

/** 🧮️ One row per core module, nested components included, in file order. */
export function componentCoreExtentsV1(bytes: Uint8Array, start = 0, end = bytes.length): ComponentCoreExtentV1[] {
  if (bytes[start + 1] !== 0x61 || bytes[start + 2] !== 0x73 || bytes[start + 3] !== 0x6d) throw Error("WebAssembly binary required");
  if (bytes[start + 6] === 0) {
    const declared = sections(bytes, start, end).find(row => row.id === 3);
    return [{ bytes: end - start, functions: declared ? unsigned(bytes, declared.from).value : 0 }];
  }
  return sections(bytes, start, end).flatMap(row => row.id === 1 || row.id === 4 ? componentCoreExtentsV1(bytes, row.from, row.to) : []);
}

/** 🚧️ Ends the build with both measures when a core exceeds the browser function limit or, for a core that will be optimized, the optimizer bound. */
export function requireComponentCoreBoundsV1(cores: readonly ComponentCoreExtentV1[], optimizerBytes: number | null): void {
  for (const core of cores) {
    if (core.functions > BROWSER_MAXIMUM_CORE_FUNCTIONS_V1 || optimizerBytes !== null && core.bytes > optimizerBytes) throw Error(`WebAssembly core of ${core.bytes} bytes and ${core.functions} functions exceeds ${BROWSER_MAXIMUM_CORE_FUNCTIONS_V1} functions${optimizerBytes === null ? "" : ` or the optimizer bound of ${optimizerBytes} bytes`}; shrink the component`);
  }
}
