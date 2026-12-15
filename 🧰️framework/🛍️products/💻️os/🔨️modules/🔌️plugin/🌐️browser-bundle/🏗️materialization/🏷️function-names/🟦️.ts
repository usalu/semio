/** 🏷️ Function names of a plugin core module: reads the `name` custom section (function subsection) into an index map over the whole function index space (imports first), demangles Rust legacy symbols, and renders the `<core>.names.json` sidecar the guest profiler resolves `f<index>` through.
 * @see https://webassembly.github.io/spec/core/appendix/custom.html#name-section */
import schema from "./🧬️schema/🔣️.json" with { type: "json" };

const policy = schema.definitions.Policy.const;
const HEADER = [0, 97, 115, 109, 1, 0, 0, 0];
const ESCAPES: Readonly<Record<string, string>> = Object.freeze({ SP: "@", BP: "*", RF: "&", LT: "<", GT: ">", LP: "(", RP: ")", C: "," });

/** 🧮️ The names of one core module: how many functions it imports and defines, and the name of every named function by index. */
export interface FunctionNamesV1 { readonly imported: number; readonly functions: number; readonly names: ReadonlyMap<number, string> }

/** 📄️ The `<core>.names.json` document. */
export interface FunctionNamesSidecarV1 { readonly version: 1; readonly core: string; readonly imported: number; readonly functions: number; readonly names: Readonly<Record<string, string>> }

function leb(bytes: Uint8Array, at: number, limit: number): readonly [number, number] {
  let value = 0, shift = 0, position = at;
  for (;;) {
    if (position >= limit || shift > 28) throw Error("Invalid WebAssembly integer");
    const byte = bytes[position++]!;
    value += (byte & 127) * 2 ** shift;
    shift += 7;
    if (!(byte & 128)) return [value, position];
  }
}

function demangleSegment(segment: string): string {
  const body = segment.startsWith("_$") ? segment.slice(1) : segment;
  let out = "";
  for (let i = 0; i < body.length;) {
    if (body.startsWith("..", i)) { out += "::"; i += 2; continue; }
    if (body[i] === "$") {
      const end = body.indexOf("$", i + 1), code = end < 0 ? "" : body.slice(i + 1, end), unicode = /^u([0-9a-f]+)$/u.exec(code);
      const text = unicode ? String.fromCodePoint(parseInt(unicode[1]!, 16)) : ESCAPES[code];
      if (text !== undefined) { out += text; i = end + 1; continue; }
    }
    out += body[i++];
  }
  return out;
}

/** 🧵️ Demangles a Rust legacy symbol (`_ZN<len><ident>…17h<16 hex>E`) to its path without the hash; any other name is returned as written. */
export function demangleRustLegacyV1(symbol: string): string {
  if (!symbol.startsWith("_ZN") || !symbol.endsWith("E")) return symbol;
  const segments: string[] = [];
  let at = 3;
  const end = symbol.length - 1;
  while (at < end) {
    const digits = /^[0-9]+/u.exec(symbol.slice(at, end));
    if (!digits) return symbol;
    const length = Number(digits[0]), start = at + digits[0].length;
    if (length === 0 || start + length > end) return symbol;
    segments.push(symbol.slice(start, start + length));
    at = start + length;
  }
  if (segments.length > 1 && /^h[0-9a-f]{16}$/u.test(segments[segments.length - 1]!)) segments.pop();
  return segments.length === 0 ? symbol : segments.map(demangleSegment).join("::");
}

/** 🔎️ Reads the function names of a core module: imports counted from the import section, definitions from the function section, names from the function subsection of the `name` custom section (none when the module carries no name section). */
export function readFunctionNamesV1(bytes: Uint8Array): FunctionNamesV1 {
  if (bytes.length < 8 || HEADER.some((value, index) => bytes[index] !== value)) throw Error("Invalid WebAssembly core header");
  const decoder = new TextDecoder("utf-8", { fatal: true });
  let imported = 0, defined = 0;
  const names = new Map<number, string>();
  for (let at = 8; at < bytes.length;) {
    const id = bytes[at]!, [length, start] = leb(bytes, at + 1, bytes.length), end = start + length;
    if (end > bytes.length) throw Error("Truncated WebAssembly section");
    if (id === 2) {
      let [count, cursor] = leb(bytes, start, end);
      for (; count > 0; count--) {
        for (let part = 0; part < 2; part++) { const [size, next] = leb(bytes, cursor, end); cursor = next + size; }
        const kind = bytes[cursor++]!;
        if (kind === 0) { imported++; cursor = leb(bytes, cursor, end)[1]; }
        else if (kind === 1) { cursor++; const flags = bytes[cursor++]!; cursor = leb(bytes, cursor, end)[1]; if (flags & 1) cursor = leb(bytes, cursor, end)[1]; }
        else if (kind === 2) { const flags = bytes[cursor++]!; cursor = leb(bytes, cursor, end)[1]; if (flags & 1) cursor = leb(bytes, cursor, end)[1]; }
        else if (kind === 3) cursor += 2;
        else throw Error(`Unsupported import kind ${kind}`);
      }
    } else if (id === 3) defined = leb(bytes, start, end)[0];
    else if (id === 0) {
      const [size, cursor] = leb(bytes, start, end);
      if (decoder.decode(bytes.subarray(cursor, cursor + size)) === policy.nameSection) {
        for (let sub = cursor + size; sub < end;) {
          const kind = bytes[sub]!, [subLength, subStart] = leb(bytes, sub + 1, end), subEnd = subStart + subLength;
          if (subEnd > end) throw Error("Truncated name subsection");
          if (kind === policy.functionSubsection) {
            let [count, entry] = leb(bytes, subStart, subEnd);
            for (; count > 0; count--) {
              const [index, afterIndex] = leb(bytes, entry, subEnd), [nameLength, nameStart] = leb(bytes, afterIndex, subEnd);
              if (nameStart + nameLength > subEnd) throw Error("Truncated function name");
              names.set(index, decoder.decode(bytes.subarray(nameStart, nameStart + nameLength)));
              entry = nameStart + nameLength;
            }
          }
          sub = subEnd;
        }
      }
    }
    at = end;
  }
  return Object.freeze({ imported, functions: imported + defined, names });
}

/** 📄️ Renders the sidecar of one core: every named function by index, demangled, in ascending index order. */
export function functionNamesSidecarV1(core: string, bytes: Uint8Array): FunctionNamesSidecarV1 {
  const read = readFunctionNamesV1(bytes), names: Record<string, string> = {};
  for (const index of [...read.names.keys()].sort((a, b) => a - b)) names[String(index)] = demangleRustLegacyV1(read.names.get(index)!).slice(0, policy.maximumNameChars);
  return Object.freeze({ version: 1, core, imported: read.imported, functions: read.functions, names: Object.freeze(names) });
}

/** 🏷️ The sidecar file name of a core file. */
export function functionNamesSidecarNameV1(core: string): string { return core + policy.sidecarSuffix; }

/** 🙈️ Whether a file is a function name sidecar, which the shipped distribution leaves out. */
export function isFunctionNamesSidecarV1(file: string): boolean { return file.endsWith(policy.sidecarSuffix); }
