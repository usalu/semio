const IMP = 'import { Script, BundleScript, ScriptRouter, receiveScriptProcessInvocation, runScriptMain, runRepoScriptMain, createIssuedResourceControlV1 } from "../../🏃️process/🟦️.ts";\nimport { resolve, dirname } from "node:path";\nimport { fileURLToPath } from "node:url";\nimport { runCmd } from "../x/🟦️.ts";\nimport type { Kind } from "../k/🟦️.ts";\n';
const CLASS = (body, extra = "") => `class TestScript extends Script { async run(args: string[]): Promise<void> { ${body} } }\n${extra}`;
const TAIL = 'const router = new ScriptRouter(import.meta.dirname).register("t", TestScript);\nawait receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original, defaultCommand: "t" }));\n';
const router = (body, tail = TAIL, head = IMP) => head + CLASS(body) + tail;
export const synthetic = [];
const add = (name, content, max) => synthetic.push([name, content, max]);

for (const [name, text] of Object.entries({
  empty: "", spaces: "   \n\t ", hashbang: "#!/usr/bin/env repo\n", hashbangNoNewline: "#!/x", lone: ";;;",
  hex: "const a = 0x1f;", numSep: "const a = 1_000;", badSep: "const a = 1__0;", badBin: "const a = 0b102;", exp: "const a = 1e5 + 1.5e+3 + .5;", trailingDot: "const a = 5.;", big: "const a = 10n;", badBig: "const a = 1.5n;", octalLegacy: "const a = 0123;", numIdent: "const a = 3in;",
  strEsc: "const a = 'a\\nb\\x41\\u{1F600}\\u00e9\\0';", strBad: "const a = 'unterminated", strLine: "const a = \"a\\\nb\";", strEight: "const a = '\\8';", strBadHex: "const a = '\\xZZ';", strBadU: "const a = '\\u{110000}';",
  tpl: "const a = `a${b}c${d + 1}`;", tplNested: "const a = `a${`n${x}`}`;", tplObj: "const a = `${ {a:1}.a }`;", tplOpen: "const a = `x${", tplEsc: "const a = `a\\`b`;", tplBadExpr: "const a = `${1 +}`;",
  regex: "const a = /ab[/]c/gi; const b = x / y / z;", regexAfterParen: "if (x) /re/.test(y);", divAfterParen: "const a = (b) / 2;", regexBad: "const a = /abc\n/;", regexUnclosed: "const a = /abc",
  comments: "/* x */ a // y\n/* z */", blockOpen: "a /* never", lineComment: "// only",
  uniIdent: "const café = 1; const 日本 = 3; const \\u0061b = 2; const \\u{62}c = 4;", emojiIdent: "const 🧪 = 1;", badEscapeIdent: "const \\u00zz = 1;", backslash: "const a = \;",
  ops: "a ?? b ||= c; a >>> b >>= c; a ** b **= d; a?.b?.[c]; a++ + --b;", dotNumber: "a.b.c = .5;",
  importDefault: 'import a from "x";', importNs: 'import * as a from "x";', importNamed: 'import { a, b as c, type d } from "x";', importType: 'import type { A } from "x";', importMixed: 'import a, { b } from "x";', importSide: 'import "x";', importBad: 'import { a b } from "x";', importFromMissing: 'import a "x";', importDynamic: 'import("x");', importTypeDefault: 'import type A from "x";',
  exportFn: "export function a(b: string): void { c(b); }", exportConst: "export const a = 1;", exportAsync: "export async function a() { await b(); }",
  fnReturnType: "function a(b: string, c?: number, { d, e: f }: X = {}, [g, h]: Y): Promise<void> { return b; }", fnNoBody: "function a(b);", fnDecorated: "function a(@b c) {}",
  asyncFnNewline: "async\nfunction a() {}", asyncArrow: "const a = async (b) => c; const d = async e => f; const g = async function h() {};", arrowBlock: "const a = (b, c) => { return b + c; };", arrowDestructure: "const a = ({ b, c }) => b;",
  classRun: "class A extends B { run(args: string[]): void { c(); } }", classTwo: "class A extends B { run() {} run() {} }", classOther: "class A extends B { go() {} }", classNoExtends: "class A { run() {} }", classAsync: "class A extends B { async run(): Promise<void> {} }", classDecor: "class A extends B { @x run() {} }", classCall: "class A extends mix(B) { run() {} }",
  ifElse: "if (a) b(); else if (c) d(); else { e(); }", ifNoElseStmt: "if (a) b(); else", forOf: "for (const x of y) z(x);", forOfDestruct: "for (const [a, b] of c) { d(); }", forLet: "for (let i = 0; i < 3; i++) {}", forIn: "for (const x in y) {}",
  retNewline: "function a() { return\n b; }", retBare: "function a() { return; }", throwNewline: "function a() { throw\n new Error('x'); }", throwOk: "function a() { throw new Error('x'); }",
  varDestruct: "const { a, b: c, ...d } = e; const [f, , g] = h; let i = 1, j = 2; var k = 3;", varDefaults: "const { a = 1, b } = c;", varNoInit: "let a;", varBadPattern: "const 1 = 2;",
  as: "const a = b as unknown as string[]; const c = d satisfies E<F>;", asBad: "const a = b as ;", nonnull: "const a = b!.c!;", cond: "const a = b ? c : d ? e : f;", condBad: "const a = b ? c;",
  newMember: "const a = new X.Y.Z(1, 2); const b = new X;", obj: "const a = { b, c: 1, 'd': 2, 3: 4, [e]: 5, ...f };", objBad: "const a = { 1 };", objGetter: "const a = { get b() { return 1; } };", arr: "const a = [1, ...b, , ];",
  unary: "const a = await b; const c = !d; const e = -f; const g = +h; delete i.j; yield k;", typeofUnary: "const a = typeof b;", voidUnary: "void 0;",
  keywords: "while (1) {}", doWhile: "do {} while (1);", sw: "switch (a) {}", tryCatch: "try {} catch {}", brk: "break;", dbg: "debugger;", iface: "interface A {}", typeAlias: "type A = string;", decorator: "@a class B extends C {}", wth: "with (a) {}",
  block: "{ a(); { b(); } }", blockOpen: "{ a();", semis: ";;a();;b()\n;c()", asi: "a()\nb()\n(c)", chain: "a.b.c(d)(e)[f].g?.h();",
  parenArrowTypes: "const a = (b: string): void => {};", genericCall: "a<string>(b);", lt: "a < b > c;",
  assignOps: "a = b += c -= d *= e /= f ??= g;", logical: "a && b || c ?? d;", compare: "a === b !== c == d != e <= f >= g;",
  superDeep: "(((((((((((((((a)))))))))))))))();", unicodeWs: "a = b ;", crlf: "a();\r\nb();\r\n", lineSep: "a() b()",
  stringKeyTpl: "const a = `x${'y'}z`;", astral: "const a = '😀'; const 𠮷 = 1;", bom: "﻿const a = 1;",
})) add(name, text);

add("router-valid", router('const control = createIssuedResourceControlV1(this.invocation, "x", 0);\n await runCmd(process.execPath, ["a"].map(p => resolve(this.root, p)), { cwd: this.root });'));
add("router-valid-max2", router('runCmd("a");\n runCmd("b");\n runCmd("c");'), 2);
add("router-valid-max3", router('runCmd("a");\n runCmd("b");\n runCmd("c");'), 3);
add("router-empty-body", router(""));
add("router-let", router('let a = runCmd("x");'));
add("router-var", router('var a = 1;'));
add("router-if-throw", router('if (args.length === 0) { throw new Error("x" + args[0]); }\n runCmd("a");'));
add("router-throw-unguarded", router('throw new Error("x");'));
add("router-if-return", router('if (args.includes("a")) return;\n runCmd("a");'));
add("router-return-expr", router('return runCmd("a");'));
add("router-for", router('for (const f of ["a", "b"]) { runCmd(f); }'));
add("router-for-nonfinite", router('for (const f of args) { runCmd(f); }'));
add("router-map", router('const files = ["a", "b"].map(p => resolve(this.root, p));\n runCmd("x", files);'));
add("router-flatmap-block", router('const files = ["a"].flatMap(p => { return [p]; });\n runCmd("x", files);'));
add("router-some", router('const a = ["x"]; if (args.some(v => v === "x")) { runCmd("a"); }'));
add("router-regex-test", router('if (/^a/u.test(args[0])) { runCmd("a"); }'));
add("router-at", router('const a = args.at(0); runCmd("a", [a]);'));
add("router-closure", router('const go = (a) => runCmd(a);\n go("x");'));
add("router-closure-block", router('const go = (a) => { runCmd(a); };\n go("x");'));
add("router-closure-defaults", router('const go = (a = 1) => runCmd(a);\n go("x");'));
add("router-console", router('console.log("a" + args[0]);\n console.error("b");'));
add("router-process-exit", router('process.exit(1);'));
add("router-process-exit-bad", router('process.exit();'));
add("router-template", router('runCmd(`a${args[0]}b`);'));
add("router-object-arg", router('runCmd("a", { cwd: this.root, env: { ...process.env } });'));
add("router-binary-arg", router('runCmd(args[0] ?? "x", args.length > 0 && true);'));
add("router-cond-arg", router('runCmd(args.length ? "a" : "b");'));
add("router-new-receipt", router('const r = new Thing(1);\n runCmd(r);', undefined));
add("router-error-ctor", router('if (args[0]) { throw new Error("x" + 1 + args[0]); }\n runCmd("a");'));
add("router-class-method-run", router('await new Other().run(args);'));
add("router-member-import", router('await fileURLToPath(import.meta.url);'));
add("router-import-meta", router('runCmd(import.meta.dirname, import.meta.url);'));
add("router-await-nest", router('await (await runCmd("a"));'));
add("router-bang", router('runCmd(!args[0]);'));
add("router-block-inner", router('{ runCmd("a"); }'));
add("router-nonnull", router('runCmd(args[0]!);'));
add("router-assignment-body", router('args = 1;'));
add("router-await-import-test", 'import { Script, ScriptRouter, receiveScriptProcessInvocation, runScriptMain } from "../../🏃️process/🟦️.ts";\n' + CLASS('const { x } = await import("./🧪️tests/🟦️.ts"); await x(1);') + TAIL);
add("router-no-class", IMP + TAIL.replace("TestScript", "Missing"));
add("router-two-terminals", router('runCmd("a");', TAIL + TAIL.replace("const router", "const router2")));
add("router-no-terminal", router('runCmd("a");', 'const router = new ScriptRouter(import.meta.dirname).register("t", TestScript);\n'));
add("router-class-unwired", router('runCmd("a");', 'const router = new ScriptRouter(import.meta.dirname);\nawait receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original }));\n'));
add("router-main-guard", router('runCmd("a");', 'const router = new ScriptRouter(import.meta.dirname).register("t", TestScript);\nif (import.meta.main) { await router.run(process.argv.slice(2)); }\n'));
add("router-main-guard-const", router('runCmd("a");', 'if (import.meta.main) { const router = new ScriptRouter(import.meta.dirname).register("t", TestScript); await router.run(process.argv.slice(2)); }\n'));
add("router-main-guard-else", router('runCmd("a");', 'const router = new ScriptRouter(import.meta.dirname).register("t", TestScript);\nif (import.meta.main) { await router.run(process.argv.slice(2)); } else { runCmd("a"); }\n'));
add("router-main-guard-bad-slice", router('runCmd("a");', 'const router = new ScriptRouter(import.meta.dirname).register("t", TestScript);\nif (import.meta.main) { await router.run(process.argv.slice(3)); }\n'));
add("router-main-guard-no-await", router('runCmd("a");', 'const router = new ScriptRouter(import.meta.dirname).register("t", TestScript);\nif (import.meta.main) { router.run(process.argv.slice(2)); }\n'));
add("router-register-chain", router('runCmd("a");', 'const router = new ScriptRouter(import.meta.dirname).register("t", TestScript).register("u", [TestScript]).register("v", { a: TestScript });\nawait receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original }));\n'));
add("router-register-spread", router('runCmd("a");', 'const router = new ScriptRouter(import.meta.dirname).register("t", ...TestScript);\nawait receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original }));\n'));
add("router-register-template", router('runCmd("a");', 'const router = new ScriptRouter(import.meta.dirname).register(`t${resolve}`, TestScript);\nawait receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original }));\n'));
add("router-register-dirname", router('runCmd("a");', 'const router = new ScriptRouter(dirname(fileURLToPath(import.meta.url))).register("t", TestScript);\nawait receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original }));\n'));
add("router-register-computed", router('runCmd("a");', 'const router = new ScriptRouter(import.meta.dirname).register("t", { [resolve]: TestScript, b: 1 });\nawait receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original }));\n'));
add("router-register-binary", router('runCmd("a");', 'const router = new ScriptRouter(import.meta.dirname).register("t", TestScript ?? undefined === 1 ? 2 : 3);\nawait receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original }));\n'));
add("router-env-default", router('runCmd("a");', 'process.env.FOO_BAR ??= "1";\n' + TAIL));
add("router-env-default-late", router('runCmd("a");', TAIL + 'process.env.FOO_BAR ??= "1";\n'));
add("router-env-default-lower", router('runCmd("a");', 'process.env.fooBar ??= "1";\n' + TAIL));
add("router-env-default-num", router('runCmd("a");', 'process.env.FOO ??= 5;\n' + TAIL));
add("router-env-default-twice", router('runCmd("a");', 'process.env.FOO ??= "1";\nprocess.env.BAR ??= "1";\n' + TAIL));
add("router-env-guard", router('runCmd("a");', 'if (process.argv[2] === "x") { process.env.FOO ??= "1"; }\n' + TAIL));
add("router-env-guard-multi", router('runCmd("a");', 'if (process.argv[2] === "x") { process.env.FOO ??= "1"; process.env.BAR ??= "1"; }\n' + TAIL));
add("router-env-guard-bad", router('runCmd("a");', 'if (process.argv[2] === x) { process.env.FOO ??= "1"; }\n' + TAIL));
add("router-vitest", 'import { Script, ScriptRouter, receiveScriptProcessInvocation, runScriptMain } from "../../🏃️process/🟦️.ts";\n' + CLASS('runCmd("a");') + 'if (import.meta.vitest) { const { describe } = await import("./🧪️tests/🟦️.ts"); await describe(import.meta.vitest, import.meta.dir, import.meta.url); }\n' + TAIL);
add("router-vitest-bad-path", 'import { Script, ScriptRouter, receiveScriptProcessInvocation, runScriptMain } from "../../🏃️process/🟦️.ts";\n' + CLASS('runCmd("a");') + 'if (import.meta.vitest) { const { describe } = await import("./tests/🟦️.ts"); await describe(import.meta.vitest, 1, 2); }\n' + TAIL);
add("router-vitest-twice", 'import { Script, ScriptRouter, receiveScriptProcessInvocation, runScriptMain } from "../../🏃️process/🟦️.ts";\n' + CLASS('runCmd("a");') + 'if (import.meta.vitest) { const { describe } = await import("./🧪️/🟦️.ts"); await describe(import.meta.vitest, "x", 2); }\nif (import.meta.vitest) { const { describe } = await import("./🧪️/🟦️.ts"); await describe(import.meta.vitest, "x", 2); }\n' + TAIL);
add("router-owned-program", 'import { runScriptProgram } from "./🧭️routing/🟦️.ts";\nif (import.meta.main) { runScriptProgram(); }\n');
add("router-owned-program-bad", 'import { runScriptProgram } from "./routing.ts";\nif (import.meta.main) { runScriptProgram(); }\n');
add("router-owned-program-args", 'import { runScriptProgram } from "../🧭️routing/🟦️.ts";\nif (import.meta.main) { runScriptProgram(1); }\n');
add("router-run-main", 'import { runScriptMain, ScriptRouter } from "../x/🟦️.ts";\nconst router = new ScriptRouter(import.meta.dirname);\nrunScriptMain(router, { a: 1 });\n');
add("router-run-main-bad", 'import { runScriptMain } from "../x/🟦️.ts";\nrunScriptMain(foo(1));\n');
add("router-run-repo-main", 'import { runRepoScriptMain } from "../x/🟦️.ts";\nrunRepoScriptMain("a", [1, 2]);\n');
add("router-received-wrong", IMP + CLASS('runCmd("a");') + 'const router = new ScriptRouter(import.meta.dirname).register("t", TestScript);\nawait receiveScriptProcessInvocation(process.env, runScriptMain);\n');
add("router-received-two-params", IMP + CLASS('runCmd("a");') + 'const router = new ScriptRouter(import.meta.dirname).register("t", TestScript);\nawait receiveScriptProcessInvocation(process.env, (a, b) => runScriptMain(router, { invocation: a }));\n');
add("router-received-default", IMP + CLASS('runCmd("a");') + 'const router = new ScriptRouter(import.meta.dirname).register("t", TestScript);\nawait receiveScriptProcessInvocation(process.env, (a = 1) => runScriptMain(router, { invocation: a }));\n');
add("router-received-main-guard", IMP + CLASS('runCmd("a");') + 'const router = new ScriptRouter(import.meta.dirname).register("t", TestScript);\nif (import.meta.main) { await receiveScriptProcessInvocation(process.env, original => router.run(process.argv.slice(2), original)); }\n');
add("router-received-main-guard-bad", IMP + CLASS('runCmd("a");') + 'const router = new ScriptRouter(import.meta.dirname).register("t", TestScript);\nif (import.meta.main) { await receiveScriptProcessInvocation(process.env, original => router.run(process.argv.slice(2), other)); }\n');
add("router-bundle", 'import { BundleScript, ScriptRouter, receiveScriptProcessInvocation, runScriptMain } from "../x/🟦️.ts";\nclass A extends BundleScript { run() { go(); } }\nconst router = new ScriptRouter(import.meta.dirname).register("a", A);\nawait receiveScriptProcessInvocation(process.env, o => runScriptMain(router, { invocation: o }));\n');
add("router-base-wrong", 'import { Other, ScriptRouter, receiveScriptProcessInvocation, runScriptMain } from "../x/🟦️.ts";\nclass A extends Other { run() { go(); } }\nconst router = new ScriptRouter(import.meta.dirname).register("a", A);\nawait receiveScriptProcessInvocation(process.env, o => runScriptMain(router, { invocation: o }));\n');
add("router-method-defaults", IMP + 'class TestScript extends Script { run(a = 1) { runCmd("a"); } }\n' + TAIL);
add("router-method-dup-param", IMP + 'class TestScript extends Script { run(a, a) { runCmd("a"); } }\n' + TAIL);
add("router-dup-import", IMP + 'import { runCmd } from "../y/🟦️.ts";\n' + CLASS('runCmd("a");') + TAIL);
add("router-dup-const", IMP + 'const router = 1;\n' + CLASS('runCmd("a");') + TAIL);
add("router-const-data", IMP + 'const names = ["a", "b"];\nconst cfg = { x: 1, y: names };\nconst n = 5;\n' + CLASS('runCmd(names, cfg, n, `${n}`);') + TAIL);
add("router-const-closure", IMP + 'const go = (a) => runCmd(a);\n' + CLASS('go("a");') + TAIL);
add("router-const-module", IMP + 'const { x } = await import("./🧪️tests/🟦️.ts");\n' + CLASS('x(1);') + TAIL);
add("router-const-destruct-defaults", IMP + 'const { a = 1 } = { a: 2 };\n' + CLASS('runCmd(a);') + TAIL);
add("router-top-expression", IMP + 'runCmd("x");\n' + CLASS('runCmd("a");') + TAIL);
add("router-top-let", IMP + 'let a = 1;\n' + CLASS('runCmd("a");') + TAIL);
add("router-top-function", IMP + 'function f() {}\n' + CLASS('runCmd("a");') + TAIL);
add("router-top-type", IMP + 'export type A = string;\n' + CLASS('runCmd("a");') + TAIL);
add("router-export-class", IMP + 'export ' + CLASS('runCmd("a");') + TAIL);
add("router-await-top", IMP + CLASS('runCmd("a");') + 'const router = await new ScriptRouter(import.meta.dirname).register("t", TestScript);\nawait receiveScriptProcessInvocation(process.env, original => runScriptMain(router, { invocation: original }));\n');
add("router-print-intrinsic", IMP + CLASS('console.log(Error);') + TAIL);
add("router-shadow-process", IMP + 'const process = 1;\n' + CLASS('runCmd(process);') + TAIL);
add("router-shadow-import", IMP + CLASS('const a = import.meta.url; runCmd(a);') + TAIL);
add("router-computed-member", IMP + CLASS('runCmd(args[0], args[args.length]);') + TAIL);
add("router-optional-member", IMP + CLASS('runCmd(args?.[0]);') + TAIL);
add("router-bad-import-type", IMP + CLASS('runCmd(new Kind());') + TAIL);
add("router-class-then-use", IMP + CLASS('runCmd(TestScript);') + TAIL);
add("router-undefined-this", IMP + CLASS('runCmd(this, undefined, this.root);') + TAIL);
add("router-process-argv-index", IMP + CLASS('runCmd(process.argv[2]);') + TAIL);
add("router-collection-bad", IMP + CLASS('["a"].forEach(x => runCmd(x));') + TAIL);
add("router-includes-bad", IMP + CLASS('args.includes(foo());') + TAIL);
add("router-some-bad", IMP + CLASS('["a"].some(x => runCmd(x));') + TAIL);
add("router-some-block", IMP + CLASS('["a"].some(x => { return 1; });') + TAIL);
add("router-test-nonregex", IMP + CLASS('"a".test(args[0]);') + TAIL);
add("router-map-nonfinite", IMP + CLASS('args.map(x => x);') + TAIL);
add("router-map-two-param", IMP + CLASS('["a"].map((x, i) => x);') + TAIL);
add("router-for-const-destructured", IMP + CLASS('for (const [a] of [["x"]]) { runCmd(a); }') + TAIL);
add("router-if-else", IMP + CLASS('if (args.length) { runCmd("a"); } else { runCmd("b"); }') + TAIL);
add("router-if-else-if", IMP + CLASS('if (args.length) runCmd("a"); else if (args[1]) runCmd("b");') + TAIL);
add("router-nested-block-return", IMP + CLASS('{ runCmd("a"); return; }') + TAIL);
add("router-many-statements", IMP + CLASS(Array.from({ length: 40 }, (_, i) => `runCmd("${i}");`).join(" ")) + TAIL);
add("router-many-statements-max", IMP + CLASS(Array.from({ length: 70 }, (_, i) => `runCmd("${i}");`).join(" ")) + TAIL, 100);
