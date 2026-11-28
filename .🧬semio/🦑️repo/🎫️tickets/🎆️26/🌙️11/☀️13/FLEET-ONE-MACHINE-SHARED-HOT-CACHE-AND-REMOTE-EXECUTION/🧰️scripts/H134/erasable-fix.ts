import ts from "typescript";
type Edit = { start: number; end: number; text: string; order: number };

export function rewriteParameterProperties(file: string, text: string): { out: string; issues: string[] } {
  const src = ts.createSourceFile(file, text, ts.ScriptTarget.Latest, true, file.endsWith("x") ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
  const edits: Edit[] = [], issues: string[] = [];
  let order = 0;
  const lineStart = (pos: number) => text.lastIndexOf("\n", pos - 1) + 1;
  const visit = (node: ts.Node) => {
    if ((ts.isClassDeclaration(node) || ts.isClassExpression(node))) {
      const ctor = node.members.find((m): m is ts.ConstructorDeclaration => ts.isConstructorDeclaration(m) && m.body !== undefined);
      const props = ctor?.parameters.filter((p) => ts.isParameterPropertyDeclaration(p, ctor)) ?? [];
      if (ctor && props.length) {
        const at = `${file}:${src.getLineAndCharacterOfPosition(ctor.getStart()).line + 1}`;
        const decls: string[] = [], assigns: string[] = [];
        let ok = true;
        for (const param of props) {
          if (ts.getDecorators(param)?.length) { issues.push(`${at} decorator`); ok = false; break; }
          const name = (param.name as ts.Identifier).text;
          const mods = (param.modifiers ?? []).filter((m) => m.kind !== ts.SyntaxKind.Decorator).map((m) => m.getText(src));
          let type = param.type?.getText(src);
          if (type === undefined && param.initializer) {
            const k = param.initializer.kind;
            type = k === ts.SyntaxKind.NumericLiteral ? "number" : k === ts.SyntaxKind.StringLiteral || k === ts.SyntaxKind.NoSubstitutionTemplateLiteral ? "string" : k === ts.SyntaxKind.TrueKeyword || k === ts.SyntaxKind.FalseKeyword ? "boolean" : undefined;
          }
          if (type === undefined && param.initializer) {
            const init = param.initializer.getText(src), made = /^new ([A-Za-z_$][\w$]*)\(/.exec(init);
            type = made ? made[1] : /\.length$|^Number\.|^Math\.|_MAX$|_MS$|_BYTES$/.test(init) ? "number" : undefined;
          }
          if (type === undefined) { issues.push(`${at} untyped ${name}`); ok = false; break; }
          decls.push(`${mods.join(" ")} ${name}${param.questionToken ? "?" : ""}: ${type};`);
          assigns.push(name);
          edits.push({ start: param.getStart(src), end: param.name.getStart(src), text: "", order: order++ });
        }
        if (!ok) { edits.length = edits.length - assigns.length; ts.forEachChild(node, visit); return; }
        const body = ctor.body!;
        const superStatement = body.statements.find((s) => ts.isExpressionStatement(s) && ts.isCallExpression(s.expression) && s.expression.expression.kind === ts.SyntaxKind.SuperKeyword);
        if (superStatement === undefined && node.heritageClauses?.some((h) => h.token === ts.SyntaxKind.ExtendsKeyword)) issues.push(`${at} no top-level super`);
        const fieldPos = ctor.getStart(src, true), fieldLineStart = lineStart(fieldPos), multi = text.slice(fieldLineStart, fieldPos).trim() === "";
        if (multi) {
          const indent = text.slice(fieldLineStart, fieldPos);
          edits.push({ start: fieldLineStart, end: fieldLineStart, text: decls.map((d) => `${indent}${d}\n`).join(""), order: order++ });
        } else {
          const before = text.slice(0, fieldPos).trimEnd().slice(-1), glue = before === ";" || before === "{" || before === "}" || before === "" ? "" : ";";
          edits.push({ start: fieldPos, end: fieldPos, text: glue + decls.join(""), order: order++ });
        }
        const open = body.getStart(src) + 1, first = body.statements[0];
        const bodyMulti = /^[ \t]*\r?\n/.test(text.slice(open));
        const anchor = superStatement ? superStatement.getEnd() : open;
        if (bodyMulti) {
          const indent = first ? text.slice(lineStart(first.getStart(src)), first.getStart(src)) : text.slice(lineStart(ctor.getStart(src)), ctor.getStart(src)) + "  ";
          edits.push({ start: anchor, end: anchor, text: assigns.map((n) => `\n${indent}this.${n} = ${n};`).join(""), order: order++ });
        } else {
          const glue = superStatement && !text.slice(anchor - 1, anchor).includes(";") ? ";" : "";
          edits.push({ start: anchor, end: anchor, text: glue + assigns.map((n) => `this.${n}=${n};`).join(""), order: order++ });
        }
      }
    }
    ts.forEachChild(node, visit);
  };
  visit(src);
  const sorted = [...edits].sort((a, b) => b.start - a.start || b.order - a.order);
  let out = text;
  for (const e of sorted) out = out.slice(0, e.start) + e.text + out.slice(e.end);
  return { out, issues };
}

export function rewriteEnums(file: string, text: string): { out: string; issues: string[] } {
  const src = ts.createSourceFile(file, text, ts.ScriptTarget.Latest, true, file.endsWith("x") ? ts.ScriptKind.TSX : ts.ScriptKind.TS);
  const edits: { start: number; end: number; text: string }[] = [], issues: string[] = [];
  const visit = (node: ts.Node) => {
    if (ts.isEnumDeclaration(node)) {
      const name = node.name.text, exported = node.modifiers?.some((m) => m.kind === ts.SyntaxKind.ExportKeyword), dense = !text.slice(node.getStart(src), node.getEnd()).includes("\n");
      let next = 0; const rows: string[] = [];
      for (const member of node.members) {
        const key = member.name.getText(src);
        if (member.initializer) {
          const init = member.initializer;
          if (ts.isNumericLiteral(init)) next = Number(init.text); else if (!ts.isStringLiteral(init)) { issues.push(`${file} computed ${key}`); return; }
          rows.push(`${key}: ${init.getText(src)}`); if (ts.isNumericLiteral(init)) next++;
        } else rows.push(`${key}: ${next++}`);
      }
      const ex = exported ? "export " : "";
      const body = dense ? `${ex}const ${name}={${rows.join(",")}} as const;${ex}type ${name}=(typeof ${name})[keyof typeof ${name}];` : `${ex}const ${name} = {\n${rows.map((r) => `  ${r},`).join("\n")}\n} as const;\n${ex}type ${name} = (typeof ${name})[keyof typeof ${name}];`;
      edits.push({ start: node.getStart(src), end: node.getEnd(), text: body });
    }
    ts.forEachChild(node, visit);
  };
  visit(src);
  let out = text;
  for (const e of edits.sort((a, b) => b.start - a.start)) out = out.slice(0, e.start) + e.text + out.slice(e.end);
  return { out, issues };
}
