/** 🔎️ Reads the icon ids that Rust source gives its utilities: direct `UtilityDefinition::new` and `utility_simple` calls, calls of local helpers that wrap them, and `utilities!` table rows. */
export function declaredUtilityIcons(source: string): string[] {
  const code = source.replace(/\/\/[^\n]*/g, "");
  const helpers = [...code.matchAll(/\bfn\s+([a-z0-9_]+)\s*\(([^)]*\bicon[a-z_]*\s*:[^)]*)\)[^{]*\{/g)]
    .filter((match) => argumentsAt(code, match.index + match[0].length - 1, "{", "}").join(",").includes("UtilityDefinition::new"))
    .map((match) => match[1]!);
  const calls = ["UtilityDefinition::new", "\\.utility_simple", ...helpers.map((name) => `(?<!fn )\\b${name}`)];
  const found = calls.flatMap((call) =>
    [...code.matchAll(new RegExp(`${call}\\s*\\(`, "g"))].flatMap((match) => {
      const last = argumentsAt(code, match.index + match[0].length - 1, "(", ")").at(-1) ?? "";
      const literal = /^"([a-z0-9]+(?:-[a-z0-9]+)*)"(?:\.into\(\))?$/.exec(last) ?? /^IconName::from\("([a-z0-9-]+)"\)$/.exec(last);
      const variant = /^IconName::([A-Z][A-Za-z0-9]*)$/.exec(last);
      return literal ? [literal[1]!] : variant ? [variant[1]!.replace(/(?<!^)(?=[A-Z])|(?<=[a-z])(?=[0-9])/g, "-").toLowerCase()] : [];
    }),
  );
  const rows = [...code.matchAll(/\butilities!\s*\{/g)].flatMap((match) =>
    [...argumentsAt(code, match.index + match[0].length - 1, "{", "}").join(",").matchAll(/"[^"]*",\s*utility_[a-z0-9_]+,\s*"([a-z0-9-]+)"/g)].map((row) => row[1]!),
  );
  return [...found, ...rows];
}

function argumentsAt(code: string, open: number, opening: string, closing: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let part = "";
  let quoted = false;
  for (let index = open; index < code.length; index++) {
    const char = code[index]!;
    if (quoted) {
      part += char;
      if (char === "\\") part += code[++index] ?? "";
      else if (char === '"') quoted = false;
      continue;
    }
    if (char === '"') quoted = true;
    if ("([{".includes(char) && depth++ === 0 && char === opening) continue;
    if (")]}".includes(char) && --depth === 0 && char === closing) break;
    if (char === "," && depth === 1) {
      parts.push(part.trim());
      part = "";
      continue;
    }
    part += char;
  }
  parts.push(part.trim());
  return parts.filter(Boolean);
}

/** 🧩️ Reads the icons that flow extension sources give their schemas and operators: `emoji:` literals, bare symbol literals of operator tables and catalogue JSON, and catalog ids of `icon` and `iconId` fields. */
export function declaredExtensionIcons(source: string): { emoji: string[]; catalog: string[] } {
  const code = source.replace(/^\s*\/\/.*$/gmu, "");
  const symbol = /^(?:emoji:)?((?:[\p{S}\p{Extended_Pictographic}#\uFE0F\u200D\u20E3])+)$/u;
  const literals = [...code.matchAll(/"((?:[^"\\\n]|\\.)*)"/g)].map((match) => match[1]!);
  const emoji = literals.flatMap((literal) => {
    const found = symbol.exec(literal)?.[1];
    return found && /[\u{2000}-\u{10FFFF}]/u.test(found) ? [found] : [];
  });
  const catalog = [...code.matchAll(/\bicon(?:_id|Id)?"?\s*(?::\s*|\(\s*)"([a-z0-9]+(?:-[a-z0-9]+)*)"/g)].map((match) => match[1]!);
  return { emoji, catalog };
}

/** 🗺️ The code points a TrueType face maps, read from its segmented-coverage (format 12) and segment-delta (format 4) `cmap` subtables; needs no outline tables, so it reads bitmap colour faces too. @see https://learn.microsoft.com/typography/opentype/spec/cmap */
export function mappedCodePoints(face: Uint8Array): Set<number> {
  const view = new DataView(face.buffer, face.byteOffset, face.byteLength);
  const table = Array.from({ length: view.getUint16(4) }, (_, index) => 12 + index * 16).find((record) => String.fromCharCode(...face.subarray(record, record + 4)) === "cmap");
  const cmap = view.getUint32(table! + 8);
  const points = new Set<number>();
  for (let record = 0; record < view.getUint16(cmap + 2); record++) {
    const subtable = cmap + view.getUint32(cmap + 8 + record * 8);
    const format = view.getUint16(subtable);
    if (format === 12) {
      for (let group = 0; group < view.getUint32(subtable + 12); group++) {
        const at = subtable + 16 + group * 12;
        for (let point = view.getUint32(at); point <= view.getUint32(at + 4); point++) points.add(point);
      }
    } else if (format === 4) {
      const segments = view.getUint16(subtable + 6) / 2;
      for (let segment = 0; segment < segments; segment++) {
        const end = view.getUint16(subtable + 14 + segment * 2);
        const start = view.getUint16(subtable + 16 + (segments + segment) * 2);
        const delta = view.getUint16(subtable + 16 + (2 * segments + segment) * 2);
        const rangeAt = subtable + 16 + (3 * segments + segment) * 2;
        const range = view.getUint16(rangeAt);
        for (let point = start; point <= end && point < 0xffff; point++) {
          const glyph = range === 0 ? (point + delta) & 0xffff : view.getUint16(rangeAt + range + (point - start) * 2);
          if (glyph !== 0) points.add(point);
        }
      }
    }
  }
  return points;
}
