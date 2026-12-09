const REGEX_PREV = new Set([..."(,=:[!&|?{};+-*%<>~^"]);
const END_WORDS = /(?:^|[^\w$])(?:return|typeof|case|void|delete|throw|in|of|new|yield|await|else|do)$/u;
const skipTemplate = (text, i) => {
  let j = i + 1;
  while (j < text.length) {
    if (text[j] === "\\") j += 2;
    else if (text[j] === "`") return j + 1;
    else if (text[j] === "$" && text[j + 1] === "{") j = skipBraces(text, j + 2);
    else j++;
  }
  return text.length;
};
const skipBraces = (text, from) => {
  let depth = 1, prev = "{", j = from;
  while (j < text.length) {
    const end = skipAt(text, j, prev);
    if (end >= 0) { j = end; prev = "x"; continue; }
    const c = text[j];
    if (c === "{") depth++;
    else if (c === "}" && --depth === 0) return j + 1;
    if (!/\s/u.test(c)) prev = c;
    j++;
  }
  return text.length;
};
export const skipAt = (text, i, prev, before) => {
  const c = text[i], n = text[i + 1];
  if (c === '"' || c === "'") { let j = i + 1; while (j < text.length && text[j] !== c && text[j] !== "\n") { if (text[j] === "\\") j++; j++; } return j + 1; }
  if (c === "`") return skipTemplate(text, i);
  if (c === "/" && n === "/") { const j = text.indexOf("\n", i); return j < 0 ? text.length : j; }
  if (c === "/" && n === "*") { const j = text.indexOf("*/", i + 2); return j < 0 ? text.length : j + 2; }
  if (c === "/" && (prev === undefined || REGEX_PREV.has(prev) || (before !== undefined && END_WORDS.test(before)))) {
    let j = i + 1, cls = false;
    while (j < text.length && text[j] !== "\n") {
      const d = text[j];
      if (d === "\\") j += 2;
      else if (d === "[") { cls = true; j++; }
      else if (d === "]") { cls = false; j++; }
      else if (d === "/" && !cls) { j++; break; }
      else j++;
    }
    while (/[a-z]/u.test(text[j] ?? "")) j++;
    return j;
  }
  return -1;
};
export const codeMask = (text) => {
  const mask = new Uint8Array(text.length);
  const scan = (from, stopAtBrace) => {
    let depth = 1, prev, j = from;
    while (j < text.length) {
      const c = text[j];
      if (c === "`") {
        let k = j + 1;
        while (k < text.length) {
          if (text[k] === "\\") k += 2;
          else if (text[k] === "`") { k++; break; }
          else if (text[k] === "$" && text[k + 1] === "{") k = scan(k + 2, true);
          else k++;
        }
        j = k; prev = "x"; continue;
      }
      const end = skipAt(text, j, prev, text.slice(Math.max(0, j - 12), j));
      if (end >= 0) { j = end; prev = "x"; continue; }
      if (stopAtBrace) { if (c === "{") depth++; else if (c === "}" && --depth === 0) return j + 1; }
      mask[j] = 1;
      if (!/\s/u.test(c)) prev = c;
      j++;
    }
    return text.length;
  };
  scan(0, false);
  return mask;
};
export const parseArgs = (text, open) => {
  const args = [];
  let depth = 0, i = open + 1, start = i, prev;
  while (i < text.length) {
    const end = skipAt(text, i, prev, text.slice(Math.max(0, i - 12), i));
    if (end >= 0) { i = end; prev = "x"; continue; }
    const c = text[i];
    if (c === "(" || c === "[" || c === "{") depth++;
    else if (c === ")" || c === "]" || c === "}") { if (depth === 0) { args.push([start, i]); return { args, close: i }; } depth--; }
    else if (c === "," && depth === 0) { args.push([start, i]); start = i + 1; }
    if (!/\s/u.test(c)) prev = c;
    i++;
  }
  return undefined;
};
export const matchClose = (text, open) => { const p = parseArgs(text, open); return p?.close; };
