import {globSpecV1,entryHashV1,hexOfV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🧮️derived-nodes/🧩️kinds/🟨️.mjs";
import {writeFileSync} from "node:fs";

const paths=["a.ts","src/a.ts","src/b.tsx","src/deep/er/c.ts","src/deep/er/c.test.ts","src/a.test.ts","pkg/app/src/a.ts","pkg/app/src/x/y.tsx","pkg/app/package.json","pkg/app/a.json","pkg/other/src/a.ts","pkg/a/m.rs","pkg/b/m.rs","pkg/c/m.rs","tools/x.json","tools/xy.json","abc.txt","a.c.txt","a/c.txt","foo","xfoo","dir/foo","dir/xfoo","x/y","x/a/y","x/a/b/y","x/ay","é/ü.ts","a\nb.ts","src/a\nb.ts","dir/.hidden","dir/a{b}.ts","dir/a{b.ts","[x]/y.ts","a+b.ts","a.b","aXb"];
const cases:[string,string[]][]=[
 ["",["**/*.ts"]],["",["src/**"]],["pkg/app",["{projectRoot}/src/**/*.{ts,tsx}"]],["pkg/app",["src/**/*.{ts,tsx}","package.json"]],
 ["",["**/*.ts","!**/*.test.ts"]],["pkg/app",["{workspaceRoot}/tools/x.json"]],["",["a?c.txt"]],["",["pkg/{a,b}/**"]],["",["**foo"]],["",["**/foo"]],["",["x/**/y"]],
 ["",["é/*.ts"]],["",["**/a?b.ts"]],["",["dir/a{b}.ts"]],["",["dir/a{b.ts"]],["",["[x]/y.ts"]],["",["a+b.ts","a.b"]],["pkg/app",["**"]],["",["*"]],["",["src/*"]],
 ["pkg/app",["!{projectRoot}/x","src/**"]],["",["{a,b*}/c.txt","dir/{foo,x*}"]],
];
const digests=[["src/a.ts","d1"],["a.ts","d2"],["src/b.tsx","absent"]];
const rows=cases.map(([root,patterns])=>{const spec=globSpecV1(root,patterns);return{root,patterns,bases:spec.bases,matches:paths.filter(p=>spec.has(p))};});
let acc=0n;const entries=digests.map(([p,d])=>{acc+=entryHashV1(p!,d!);return{path:p,digest:d};});
const single=entries.map(e=>hexOfV1(entryHashV1(e.path!,e.digest!)));
writeFileSync(process.argv[2]!,JSON.stringify({note:"matches and bases come from globSpecV1, sums from entryHashV1 and hexOfV1 of the derived-nodes kinds",paths,cases:rows,sums:{entries,single,total:hexOfV1(acc),empty:hexOfV1(0n)}},null,1)+"\n");
