const ident = b => b !== undefined && (b === 95 || b === 36 || b >= 128 || (b >= 48 && b <= 57) || (b >= 65 && b <= 90) || (b >= 97 && b <= 122));
const C = s => s.charCodeAt(0);
const space = b => b === 9 || b === 10 || b === 12 || b === 13 || b === 32;
const unescape = body => body.replace(/\\(?:u\{([0-9a-fA-F]+)\}|u([dD][89abAB][0-9a-fA-F]{2})\\u([dD][c-fC-F][0-9a-fA-F]{2})|u([0-9a-fA-F]{4})|x([0-9a-fA-F]{2})|(.))/gsu, (all, brace, high, low, four, two, plain) => brace !== undefined ? String.fromCodePoint(parseInt(brace, 16)) : high !== undefined ? String.fromCharCode(parseInt(high, 16), parseInt(low, 16)) : four !== undefined ? String.fromCharCode(parseInt(four, 16)) : two !== undefined ? String.fromCharCode(parseInt(two, 16)) : ({ n: "\n", r: "\r", t: "\t" })[plain] ?? plain);
class Scan {
  constructor(text) { this.t = text; this.at = 0; }
  is(s, at = this.at) { return this.t.length - at >= s.length && this.t.toString("latin1", at, at + s.length) === s; }
  in(set, b = this.t[this.at]) { return b !== undefined && set.includes(String.fromCharCode(b)); }
  blank() { for (;;) { while (space(this.t[this.at])) this.at++;
      if (this.is("//")) { while (this.at < this.t.length && this.t[this.at] !== 10) this.at++; }
      else if (this.is("/*")) { this.at += 2; while (this.at < this.t.length && !this.is("*/")) this.at++; this.at = Math.min(this.at + 2, this.t.length); }
      else return; } }
  quoted() { const q = this.t[this.at]; if (q !== 34 && q !== 39) return; const start = this.at + 1; let end = start;
    while (end < this.t.length && this.t[end] !== q && this.t[end] !== 10) end += this.t[end] === 92 ? 2 : 1;
    if (end >= this.t.length || this.t[end] !== q) { this.at = Math.min(end, this.t.length); return; }
    this.at = end + 1; return unescape(this.t.toString("utf8", start, end)); }
  skipLiteral() { const q = this.t[this.at]; this.at++; while (this.at < this.t.length && this.t[this.at] !== q) { if (this.t[this.at] === 92) this.at++; if (q !== 96 && this.t[this.at] === 10) break; this.at++; } this.at = Math.min(this.at + 1, this.t.length); }
  word() { const s = this.at; while (ident(this.t[this.at])) this.at++; return this.t.toString("utf8", s, this.at); }
  braces() { let d = 0; while (this.at < this.t.length) { const b = this.t[this.at];
      if (b === 123) d++; else if (b === 125) { d = Math.max(0, d - 1); if (d === 0) { this.at++; return; } }
      else if (b === 34 || b === 39) { this.skipLiteral(); continue; }
      else if (this.is("//") || this.is("/*")) { this.blank(); continue; }
      this.at++; } }
  typeOnly() { const at = this.at; this.blank(); let typed = false;
    if (this.word() === "type") { this.blank(); if (this.in("{*")) typed = true; else { const n = this.word(); this.blank(); typed = n !== "" && !(n === "from" && this.in("\"'")); } }
    this.at = at; return typed; }
  inlineTypes() { const at = this.at; this.blank(); let typed = this.t[this.at] === C("{"), elements = 0; this.at++;
    while (typed) { this.blank(); if (this.t[this.at] === undefined || this.t[this.at] === C("}")) break;
      typed = this.typeElement();
      while (!(this.t[this.at] === undefined || this.in(",}"))) { if (this.in("\"'")) this.skipLiteral(); else if (this.is("//") || this.is("/*")) this.blank(); else this.at++; }
      if (this.t[this.at] === C(",")) this.at++; elements++; }
    this.at = at; return typed && elements > 0; }
  typeElement() { if (this.word() !== "type") return false; this.blank(); if (this.in("\"'")) return true;
    const next = this.word(); if (next !== "as") return next !== "";
    this.blank(); const after = this.word(); if (after === "") return true; if (after !== "as") return false; this.blank(); return this.word() !== ""; }
  typeMember() { const at = this.at; this.blank(); let m = false;
    if (this.t[this.at] === C(")")) { this.at++; this.blank(); if (this.t[this.at] === C(".")) { this.at++; this.blank(); m = !["", "then", "catch", "finally"].includes(this.word()); } }
    this.at = at; return m; }
  assignment() { this.blank(); if (this.t[this.at] === C("=")) { this.at++; this.blank(); this.word(); } }
  testGuard() { const at = this.at; for (const tok of ["(", "import.meta.vitest", ")"]) { this.blank(); if (!this.is(tok)) { this.at = at; return false; } this.at += tok.length; } return true; }
  factoryCall() { const at = this.at; this.blank(); let d = 0, found;
    while (this.at < this.t.length) { const b = this.t[this.at];
      if (b === 34 || b === 39 || b === 96) { this.skipLiteral(); continue; }
      if (b === 40) d++; else if (b === 41 && d > 0) d--;
      if (d === 0) break; this.at++; }
    if (this.t[this.at] === C(")")) { this.at++; this.blank(); if (this.t[this.at] === C("(")) { this.at++; found = this.argument(); } }
    this.at = at; return found; }
  templateText() { while (this.at < this.t.length) { const b = this.t[this.at];
      if (b === 92) this.at += 2; else if (b === 96) { this.at++; return false; } else if (b === 36 && this.t[this.at + 1] === 123) { this.at += 2; return true; } else this.at++; }
    this.at = this.t.length; return false; }
  regex() { let p = this.at; while (p > 0 && space(this.t[p - 1])) p--;
    const last = this.t[p - 1];
    const asserted = last === 33 && (ident(this.t[p - 2]) || this.in(")]", this.t[p - 2]));
    const opens = last === undefined || (!asserted && this.in("(,=:[!&|?{};+-*%^~>", last)) || ["return", "typeof", "case", "throw", "yield", "await"].some(w => p >= w.length && this.is(w, p - w.length) && !ident(this.t[p - w.length - 1]));
    let end = this.at + 1, cls = false;
    while (opens && end < this.t.length && this.t[end] !== 10) { const b = this.t[end];
      if (b === 92) end++; else if (b === 91) cls = true; else if (b === 93) cls = false; else if (b === 47 && !cls) { this.at = end + 1; return; }
      end++; }
    this.at++; }
  template() { if (this.t[this.at] !== 96) return; const s = this.at + 1; this.skipLiteral(); const inner = this.t.toString("utf8", s, Math.max(s, this.at - 1)); return inner.includes("${") ? undefined : unescape(inner); }
  argument() { this.blank(); if (this.t[this.at] === C(")")) return; let l = this.quoted() ?? this.template(); this.blank(); if (l !== undefined && this.in("),")) return l; this.computed = true; }
  clause(exp) { let bound = false; for (;;) { this.blank(); const b = this.t[this.at]; if (b === undefined) return;
      if (b === 34 || b === 39) return bound || !exp ? this.quoted() : undefined;
      else if (b === 40 && !exp) { this.at++; return this.argument(); }
      else if (b === 123) { this.braces(); bound = true; }
      else if (b === 42 || b === 44) { this.at++; bound = true; }
      else if (ident(b)) { const w = this.word(); if (exp && !bound && w !== "type") return; if (w === "from") bound = true; if (!exp) bound = true; }
      else return; } }
}
export function scan(source, types) {
  const s = new Scan(Buffer.from(source)), found = []; let depth = 0; const subs = []; let muted;
  while (s.at < s.t.length) {
    const b = s.t[s.at];
    if (b === 47 && (s.t[s.at + 1] === 47 || s.t[s.at + 1] === 42)) s.blank();
    else if (b === 47) s.regex();
    else if (b === 34 || b === 39) s.skipLiteral();
    else if (b === 96) { s.at++; if (s.templateText()) subs.push(depth); }
    else if (b === 123) { depth++; s.at++; }
    else if (b === 125 && subs.length && subs[subs.length - 1] === depth) { subs.pop(); s.at++; if (s.templateText()) subs.push(depth); }
    else if (b === 125) { depth = Math.max(0, depth - 1); if (muted === depth) muted = undefined; s.at++; }
    else if (b === 59) { if (muted === depth) muted = undefined; s.at++; }
    else if (!ident(b)) s.at++;
    else {
      const start = s.at, prev = start === 0 ? 32 : s.t[start - 1], w = s.word();
      if ((prev === 46 && !(start >= 3 && s.is("...", start - 3))) || ident(prev)) continue;
      let spec;
      if (w === "if") { if (!types && s.testGuard()) muted ??= depth; }
      else if (w === "import" || w === "export") {
        const erased = !types && (s.typeOnly() || (w === "import" && s.inlineTypes()));
        const v = s.clause(w === "export");
        if (erased && w === "import") s.assignment();
        const queried = !types && w === "import" && v !== undefined && (s.typeMember() || s.t.toString("latin1", Math.max(0, start - 40), start).replace(/[\t\n\f\r ]+$/, "").endsWith("typeof"));
        if (!erased && !queried) spec = v;
      } else if (w === "require") { s.blank(); if (s.t[s.at] === 40) { s.at++; spec = s.argument(); } }
      else if (w === "createRequire") spec = s.factoryCall();
      if (muted === undefined && spec !== undefined) found.push(spec);
    }
  }
  return found;
}
