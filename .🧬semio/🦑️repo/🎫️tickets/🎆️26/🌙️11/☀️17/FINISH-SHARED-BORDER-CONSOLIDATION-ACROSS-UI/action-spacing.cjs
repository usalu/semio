const fs = require("node:fs"), path = require("node:path"), ts = require("typescript");
let count = 0, candidates = 0;
const skip = /^(?:node_modules|target|vendor|build|dist|coverage|\.|🗑|🧪|🧫|📚️stories)/u;
function inspect(file) {
  count++;
  const raw = fs.readFileSync(file,"utf8");
  if (!/gap-|gap:|space-[xy]-/.test(raw)) return;
  const source = ts.createSourceFile(file,raw,ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
  function visit(node) {
    if (ts.isJsxElement(node)) {
      const props = node.openingElement.attributes.getText(source);
      const gap = props.match(/(?:gap(?:-[xy])?|space-[xy])-(?!0\b)[\w.]+|gap:\s*[1-9][0-9.]*/);
      const direct = [];
      if (gap) {
        function child(n) {
          if (ts.isJsxElement(n) || ts.isJsxSelfClosingElement(n)) {
            const tag = (n.openingElement || n).tagName.getText(source);
            if (/button|action|input|field|select|toggle|tab$|checkbox|slider|item$|control|^a$|link$|popover$|trigger$|dropdown|combobox/i.test(tag)) direct.push(tag);
          } else if (ts.isCallExpression(n) && /^(?:action|button|renderButton|renderAction)$/.test(n.expression.getText(source))) direct.push(n.expression.getText(source));
          else ts.forEachChild(n,child);
        }
        node.children.forEach(child);
        if(direct.length>1 || direct.length && node.children.some(n=>ts.isJsxExpression(n)&&n.getText(source).includes(".map("))) {
          candidates++;
          console.log(file+":"+(source.getLineAndCharacterOfPosition(node.getStart(source)).line+1),gap[0],direct.join(" "));
        }
      }
    }
    ts.forEachChild(node,visit);
  }
  visit(source);
}
function walk(dir) {
 for (const entry of fs.readdirSync(dir,{withFileTypes:true})) {
  if(skip.test(entry.name))continue;
  const name=path.join(dir,entry.name);
  if(entry.isDirectory())walk(name);
  else if(entry.isFile()&&/\.tsx$/.test(name)&&!/(?:test|stories|spec)\.tsx$/.test(name))inspect(name);
 }
}
for(const row of require("./action-spacing.json")){
 const raw=fs.readFileSync(row.file,"utf8");
 const parsed=ts.createSourceFile(row.file,raw,ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
 require("node:assert/strict").deepEqual(parsed.parseDiagnostics.map(d=>d.messageText),[]);
 if(!raw.includes(row.required)){ console.log("missing",row.file,row.required);process.exitCode=1; }
}
walk(".");
if(candidates)process.exitCode=1;
console.log({count,candidates});
