import ts from "/Users/ueli/Documents/semio/node_modules/typescript/lib/typescript.js";
import fs from "node:fs";
const K = ts.SyntaxKind;
const mod = m => [K.PublicKeyword, K.PrivateKeyword, K.ProtectedKeyword, K.ReadonlyKeyword].includes(m.kind);
const manual = [];
const file = f => {
  const src = fs.readFileSync(f, "utf8");
  const sf = ts.createSourceFile(f, src, ts.ScriptTarget.ESNext, true, f.endsWith("x") ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
  const edits = [];
  const ln = p => sf.getLineAndCharacterOfPosition(p).line + 1;
  const indentOf = p => { const s = src.lastIndexOf("\n", p - 1) + 1; return /^[ \t]*/.exec(src.slice(s, p))[0]; };
  const visit = n => {
    if (ts.isConstructorDeclaration(n) && n.body) {
      const ps = n.parameters.filter(p => p.modifiers?.some(mod));
      if (ps.length) {
        const cls = n.parent;
        const names = ps.map(p => p.name.getText());
        let bad = ps.some(p => !ts.isIdentifier(p.name));
        const fields = ps.map(p => {
          const ms = p.modifiers.filter(m => mod(m) || m.kind === K.OverrideKeyword).map(m => m.getText()).join(" ");
          let t = p.type?.getText();
          if (!t && p.initializer) {
            const i = p.initializer;
            t = ts.isNumericLiteral(i) ? "number" : ts.isStringLiteral(i) || ts.isNoSubstitutionTemplateLiteral(i) ? "string" : i.kind === K.TrueKeyword || i.kind === K.FalseKeyword ? "boolean" : ts.isNewExpression(i) && ts.isIdentifier(i.expression) && !i.typeArguments ? i.expression.text : /^Number\.[A-Z_]+$/.test(i.getText()) ? "number" : ts.isIdentifier(i) && /^[A-Z_0-9]+$/.test(i.text) ? "number" : null;
          }
          if (!t) bad = true;
          return { ms, name: p.name.getText(), sep: p.type ? src.slice(p.name.getEnd(), p.type.getStart()) : ": ", t };
        });
        for (const m of cls.members) if (ts.isPropertyDeclaration(m) && m.initializer && !m.modifiers?.some(x => x.kind === K.StaticKeyword)) {
          const eager = x => { if (ts.isFunctionLike(x) || ts.isClassLike(x)) return false; if (x.kind === K.ThisKeyword) return true; if (ts.isIdentifier(x) && names.includes(x.text) && !(ts.isPropertyAccessExpression(x.parent) && x.parent.name === x)) return true; return ts.forEachChild(x, c => eager(c) || undefined) === true; };
          if (eager(m.initializer)) bad = true;
        }
        if (n.body.statements.some(s => false)) bad = true;
        if (bad) { manual.push(`${f}:${ln(n.getStart())}`); }
        else {
          const multi = /\n/.test(src.slice(n.getStart(), n.body.getStart()));
          const ind = indentOf(n.getStart());
          const start = n.getStart();
          const lineStart = src.lastIndexOf("\n", start - 1) + 1;
          const lead = /^[ \t]*$/.test(src.slice(lineStart, start));
          const fl = fields.map(x => `${x.ms} ${x.name}${x.sep}${x.t};`);
          const fieldText = multi ? fl.map(x => x + "\n" + ind).join("") : lead ? fl.join("") + "\n" + ind : fl.join("");
          edits.push({ pos: start, del: 0, text: fieldText });
          for (const p of ps) { const a = p.modifiers[0].getStart(), b = p.name.getStart(); edits.push({ pos: a, del: b - a, text: "" }); }
          const spaced = / = |: /.test(src.slice(n.getStart(), n.body.getEnd())) && /\n/.test(src.slice(n.getStart(), n.body.getEnd()));
          const asg = names.map(nm => spaced ? `this.${nm} = ${nm};` : `this.${nm}=${nm};`);
          const st = n.body.statements;
          const si = st.findIndex(s => ts.isExpressionStatement(s) && ts.isCallExpression(s.expression) && s.expression.expression.kind === K.SuperKeyword);
          let pos, pre = "", text;
          if (si >= 0) pos = st[si].getEnd(); else pos = n.body.getStart() + 1;
          const bodyMulti = /\n/.test(src.slice(n.body.getStart(), n.body.getEnd()));
          if (bodyMulti) { const bi = indentOf(st.length ? st[Math.max(si, 0)].getStart() : n.body.getStart()) || ind + "  "; text = asg.map(x => "\n" + (st.length ? bi : ind + "  ") + x).join(""); }
          else text = asg.join("");
          edits.push({ pos, del: 0, text });
        }
      }
    }
    ts.forEachChild(n, visit);
  };
  visit(sf);
  if (!edits.length) return 0;
  edits.sort((a, b) => b.pos - a.pos || 0);
  let out = src;
  for (const e of edits) out = out.slice(0, e.pos) + e.text + out.slice(e.pos + e.del);
  fs.writeFileSync(f, out);
  return edits.length;
};
const files = fs.readFileSync(process.argv[2], "utf8").split("\n").filter(Boolean);
let c = 0;
for (const f of files) c += file(f) ? 1 : 0;
console.error("files changed", c);
console.log(manual.join("\n"));
