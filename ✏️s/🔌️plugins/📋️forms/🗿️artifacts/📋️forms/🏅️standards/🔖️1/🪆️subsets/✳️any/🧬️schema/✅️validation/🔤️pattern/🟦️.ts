/** 🔤️ The owned linear-time pattern matcher. Subset: literals, `.`, classes with ranges and negation, `\d \D \w \W \s \S \n \r \t \f \v`
 * and escaped syntax characters, `^ $`, groups `( ) (?: )`, `|` and `* + ? {n} {n,} {n,m}` (optionally lazy). A pattern matches the
 * WHOLE text, exactly as `RegExp("^(?:" + pattern + ")$", "u")` does on the subset. */

export const PATTERN_MAX_LENGTH = 512;
export const PATTERN_MAX_REPEAT = 1000;
export const PATTERN_MAX_PROGRAM = 2000;
export const PATTERN_MAX_DEPTH = 32;

type Ranges = [number, number][];
type Node =
  | { kind: "set"; ranges: Ranges }
  | { kind: "start" }
  | { kind: "end" }
  | { kind: "sequence"; items: Node[] }
  | { kind: "choice"; items: Node[] }
  | { kind: "repeat"; node: Node; min: number; max: number | null };
type Instruction = { op: "set"; ranges: Ranges } | { op: "start" } | { op: "end" } | { op: "split"; a: number; b: number } | { op: "jump"; to: number } | { op: "match" };
export interface CompiledPattern { readonly program: readonly Instruction[] }

const MAX_CODE = 0x10ffff;
const DIGIT: Ranges = [[48, 57]];
const WORD: Ranges = [[48, 57], [65, 90], [95, 95], [97, 122]];
const SPACE: Ranges = [[9, 13], [32, 32], [160, 160], [5760, 5760], [8192, 8202], [8232, 8233], [8239, 8239], [8287, 8287], [12288, 12288], [65279, 65279]];
const DOT: Ranges = [[0, 9], [11, 12], [14, 8231], [8234, MAX_CODE]];
const SYNTAX = "^$\\.*+?()[]{}|/";

function complement(ranges: Ranges): Ranges {
  const out: Ranges = [];
  let next = 0;
  for (const [low, high] of [...ranges].sort((a, b) => a[0] - b[0])) {
    if (low > next) out.push([next, low - 1]);
    next = Math.max(next, high + 1);
  }
  if (next <= MAX_CODE) out.push([next, MAX_CODE]);
  return out;
}

const invalid = (): never => { throw new Error("invalid-pattern"); };

function parse(source: string): Node {
  const chars = Array.from(source);
  if (chars.length > PATTERN_MAX_LENGTH) invalid();
  let at = 0;
  const code = (char: string) => char.codePointAt(0)!;
  const escape = (inClass: boolean): Ranges => {
    const char = chars[at++] ?? invalid();
    switch (char) {
      case "d": return DIGIT;
      case "D": return complement(DIGIT);
      case "w": return WORD;
      case "W": return complement(WORD);
      case "s": return SPACE;
      case "S": return complement(SPACE);
      case "n": return [[10, 10]];
      case "r": return [[13, 13]];
      case "t": return [[9, 9]];
      case "f": return [[12, 12]];
      case "v": return [[11, 11]];
      default: return SYNTAX.includes(char) || inClass && char === "-" ? [[code(char), code(char)]] : invalid();
    }
  };
  const set = (): Ranges => {
    const negated = chars[at] === "^";
    if (negated) at++;
    const ranges: Ranges = [];
    const item = (): Ranges => chars[at] === "\\" ? (at++, escape(true)) : [[code(chars[at]!), code(chars[at++]!)]];
    while (at < chars.length && chars[at] !== "]") {
      const low = item();
      if (chars[at] === "-" && at + 1 < chars.length && chars[at + 1] !== "]") {
        at++;
        const high = item();
        if (low.length !== 1 || high.length !== 1 || low[0]![0] !== low[0]![1] || high[0]![0] !== high[0]![1] || low[0]![0] > high[0]![0]) invalid();
        ranges.push([low[0]![0], high[0]![0]]);
      } else ranges.push(...low);
    }
    if (chars[at++] !== "]") invalid();
    return negated ? complement(ranges) : ranges;
  };
  const number = (): number => {
    let digits = "";
    while (chars[at] !== undefined && chars[at]! >= "0" && chars[at]! <= "9") digits += chars[at++];
    const value = digits === "" || digits.length > 4 ? invalid() : Number(digits);
    return value > PATTERN_MAX_REPEAT ? invalid() : value;
  };
  const quantified = (node: Node): Node => {
    let min: number, max: number | null;
    switch (chars[at]) {
      case "*": at++; min = 0; max = null; break;
      case "+": at++; min = 1; max = null; break;
      case "?": at++; min = 0; max = 1; break;
      case "{":
        at++;
        min = number();
        max = min;
        if (chars[at] === ",") { at++; max = chars[at] === "}" ? null : number(); }
        if (chars[at++] !== "}" || max !== null && max < min) invalid();
        break;
      default: return node;
    }
    if (node.kind === "start" || node.kind === "end") invalid();
    if (chars[at] === "?") at++;
    return { kind: "repeat", node, min, max };
  };
  const choice = (depth: number): Node => {
    if (depth > PATTERN_MAX_DEPTH) invalid();
    const branches: Node[] = [];
    for (;;) {
      const items: Node[] = [];
      while (at < chars.length && chars[at] !== "|" && chars[at] !== ")") {
        const char = chars[at++]!;
        let node: Node;
        if (char === "(") {
          if (chars[at] === "?") { at++; if (chars[at++] !== ":") invalid(); }
          node = choice(depth + 1);
          if (chars[at++] !== ")") invalid();
        } else if (char === "[") node = { kind: "set", ranges: set() };
        else if (char === ".") node = { kind: "set", ranges: DOT };
        else if (char === "^") node = { kind: "start" };
        else if (char === "$") node = { kind: "end" };
        else if (char === "\\") node = { kind: "set", ranges: escape(false) };
        else if ("*+?{}]".includes(char)) node = invalid();
        else node = { kind: "set", ranges: [[code(char), code(char)]] };
        items.push(quantified(node));
      }
      branches.push({ kind: "sequence", items });
      if (chars[at] !== "|") break;
      at++;
    }
    return { kind: "choice", items: branches };
  };
  const root = choice(0);
  if (at !== chars.length) invalid();
  return root;
}

/** 🏗️ Compiles `source` into a bounded program; throws `invalid-pattern` outside the subset or its bounds. */
export function compilePattern(source: string): CompiledPattern {
  const program: Instruction[] = [];
  let work = 0;
  const push = (instruction: Instruction): number => { if (program.length >= PATTERN_MAX_PROGRAM) invalid(); program.push(instruction); return program.length - 1; };
  const emit = (node: Node): void => {
    if (++work > PATTERN_MAX_PROGRAM * 4) invalid();
    switch (node.kind) {
      case "set": push({ op: "set", ranges: node.ranges }); break;
      case "start": push({ op: "start" }); break;
      case "end": push({ op: "end" }); break;
      case "sequence": for (const item of node.items) emit(item); break;
      case "choice": {
        const jumps: number[] = [];
        for (let index = 0; index < node.items.length; index++) {
          if (index === node.items.length - 1) { emit(node.items[index]!); break; }
          const split = push({ op: "split", a: 0, b: 0 });
          emit(node.items[index]!);
          jumps.push(push({ op: "jump", to: 0 }));
          program[split] = { op: "split", a: split + 1, b: program.length };
        }
        for (const jump of jumps) program[jump] = { op: "jump", to: program.length };
        break;
      }
      case "repeat": {
        for (let index = 0; index < node.min; index++) emit(node.node);
        if (node.max === null) {
          const split = push({ op: "split", a: 0, b: 0 });
          emit(node.node);
          push({ op: "jump", to: split });
          program[split] = { op: "split", a: split + 1, b: program.length };
        } else {
          const splits: number[] = [];
          for (let index = node.min; index < node.max; index++) { splits.push(push({ op: "split", a: 0, b: 0 })); emit(node.node); }
          for (const split of splits) program[split] = { op: "split", a: split + 1, b: program.length };
        }
        break;
      }
    }
  };
  emit(parse(source));
  push({ op: "match" });
  return { program };
}

/** ✅️ Whether the whole of `text` matches, in time linear in its length. */
export function patternMatches(pattern: CompiledPattern, text: string): boolean {
  const { program } = pattern;
  const chars = Array.from(text, char => char.codePointAt(0)!);
  const seen = new Int32Array(program.length).fill(-1);
  const close = (from: number, position: number, out: number[]): void => {
    const pending = [from];
    while (pending.length) {
      const index = pending.pop()!;
      if (seen[index] === position) continue;
      seen[index] = position;
      const instruction = program[index]!;
      if (instruction.op === "jump") pending.push(instruction.to);
      else if (instruction.op === "split") pending.push(instruction.a, instruction.b);
      else if (instruction.op === "start") { if (position === 0) pending.push(index + 1); }
      else if (instruction.op === "end") { if (position === chars.length) pending.push(index + 1); }
      else out.push(index);
    }
  };
  let current: number[] = [];
  close(0, 0, current);
  for (let position = 0; position < chars.length && current.length > 0; position++) {
    const next: number[] = [];
    for (const index of current) {
      const instruction = program[index]!;
      if (instruction.op === "set" && instruction.ranges.some(([low, high]) => chars[position]! >= low && chars[position]! <= high)) close(index + 1, position + 1, next);
    }
    current = next;
  }
  return current.some(index => program[index]!.op === "match");
}
