/** 🔓️ Input of the ticket: removes the dead `if (python)` wrappers left after `python` became the pinned interpreter (`requireTestToolV1("python")`, always a string), with the TypeScript compiler API so strings, templates and nesting are read by the real parser.
 * usage: bun unwrap-dead-python-guards.ts apply N SIZE | report
 * Per file: read, parse, splice from the last match to the first, read again and write only if the file did not change in between. A block that declares a name keeps its braces (its scope stays), a block without declarations is unwrapped, a single statement replaces the `if`. */
import {readFileSync,statSync,writeFileSync} from "node:fs";
import {dirname,join,resolve} from "node:path";
import {fileURLToPath} from "node:url";
import ts from "/Users/ueli/Documents/semio/node_modules/typescript/lib/typescript.js";

const here=dirname(fileURLToPath(import.meta.url)),root=resolve(here,"../../../../../../.."),list=join(here,"🗑️generated","pinned-python-files.txt");
const owned=/\bpython\s*=\s*requireTestPythonV1\(\)/u;

const alwaysTrue=(expression:ts.Expression):boolean=>{
 while(ts.isParenthesizedExpression(expression))expression=expression.expression;
 if(ts.isIdentifier(expression))return expression.text==="python";
 if(ts.isBinaryExpression(expression)&&ts.isIdentifier(expression.left)&&expression.left.text==="python"){
  const right=expression.right,operator=expression.operatorToken.kind;
  const nothing=right.kind===ts.SyntaxKind.NullKeyword||(ts.isIdentifier(right)&&right.text==="undefined");
  return nothing&&(operator===ts.SyntaxKind.ExclamationEqualsEqualsToken||operator===ts.SyntaxKind.ExclamationEqualsToken);
 }
 return false;
};

const truth=(expression:ts.Expression):boolean|null=>{
 while(ts.isParenthesizedExpression(expression))expression=expression.expression;
 if(alwaysTrue(expression))return true;
 if(ts.isBinaryExpression(expression)&&ts.isIdentifier(expression.left)&&expression.left.text==="python"){
  const right=expression.right,nothing=right.kind===ts.SyntaxKind.NullKeyword||(ts.isIdentifier(right)&&right.text==="undefined"),operator=expression.operatorToken.kind;
  if(nothing&&(operator===ts.SyntaxKind.EqualsEqualsEqualsToken||operator===ts.SyntaxKind.EqualsEqualsToken))return false;
 }
 return null;
};

const strip=(expression:ts.Expression):ts.Expression=>{while(ts.isParenthesizedExpression(expression))expression=expression.expression;return expression;};
const isNegated=(expression:ts.Expression):boolean=>{expression=strip(expression);return ts.isPrefixUnaryExpression(expression)&&expression.operator===ts.SyntaxKind.ExclamationToken&&ts.isIdentifier(strip(expression.operand))&&(strip(expression.operand) as ts.Identifier).text==="python";};
const lineEnd=(_text:string,end:number):number=>end;

const declares=(block:ts.Block):boolean=>block.statements.some(statement=>
 ts.isFunctionDeclaration(statement)||ts.isClassDeclaration(statement)||ts.isEnumDeclaration(statement)||
 (ts.isVariableStatement(statement)));

type Edit={start:number;end:number;text:string};

function plan(source:ts.SourceFile,text:string):Edit[]{
 const edits:Edit[]=[];
 const visit=(node:ts.Node):void=>{
  if(ts.isIfStatement(node)&&alwaysTrue(node.expression)){
   const then=node.thenStatement,start=node.getStart(source);
   let replacement:string;
   if(ts.isBlock(then)){
    const inner=text.slice(then.getStart(source)+1,then.end-1);
    replacement=declares(then)?text.slice(then.getStart(source),then.end):inner.trim();
   }else replacement=text.slice(then.getStart(source),then.end);
   edits.push({start,end:node.end,text:replacement});
   return;
  }
  if(ts.isIfStatement(node)&&node.elseStatement===undefined&&isNegated(node.expression)&&(ts.isReturnStatement(node.thenStatement)||ts.isThrowStatement(node.thenStatement)||(ts.isBlock(node.thenStatement)&&node.thenStatement.statements.length===1&&(ts.isReturnStatement(node.thenStatement.statements[0]!)||ts.isThrowStatement(node.thenStatement.statements[0]!))))){
   edits.push({start:node.getStart(source),end:lineEnd(text,node.end),text:""});
   return;
  }
  if(ts.isBinaryExpression(node)){
   const kind=node.operatorToken.kind,left=strip(node.left),right=strip(node.right);
   const keep=(kept:ts.Expression)=>{edits.push({start:node.getStart(source),end:node.end,text:text.slice(kept.getStart(source),kept.end)});};
   if(kind===ts.SyntaxKind.AmpersandAmpersandToken&&alwaysTrue(left)){keep(node.right);return;}
   if(kind===ts.SyntaxKind.AmpersandAmpersandToken&&alwaysTrue(right)){keep(node.left);return;}
   if(kind===ts.SyntaxKind.BarBarToken&&isNegated(left)){keep(node.right);return;}
   if(kind===ts.SyntaxKind.BarBarToken&&isNegated(right)){keep(node.left);return;}
   if(kind===ts.SyntaxKind.QuestionQuestionToken&&ts.isIdentifier(left)&&left.text==="python"){keep(node.left);return;}
  }
  if(ts.isConditionalExpression(node)){
   const verdict=truth(node.condition);
   if(verdict!==null){
    const branch=verdict?node.whenTrue:node.whenFalse,wrapped=ts.isBinaryExpression(branch)||ts.isConditionalExpression(branch)||ts.isArrowFunction(branch)||ts.isAsExpression(branch);
    edits.push({start:node.getStart(source),end:node.end,text:wrapped?"("+text.slice(branch.getStart(source),branch.end)+")":text.slice(branch.getStart(source),branch.end)});
    return;
   }
  }
  ts.forEachChild(node,visit);
 };
 visit(source);
 return edits;
}

function convert(path:string,text:string):string{
 let current=text;
 for(let round=0;round<8;round++){
  const source=ts.createSourceFile(path,current,ts.ScriptTarget.ESNext,true,path.endsWith("x")?ts.ScriptKind.TSX:ts.ScriptKind.TS),edits=plan(source,current);
  if(edits.length===0)break;
  for(const edit of edits.sort((a,b)=>b.start-a.start))current=current.slice(0,edit.start)+edit.text+current.slice(edit.end);
 }
 return current;
}

const names=readFileSync(list,"utf8").split("\n").filter(Boolean);
const mode=process.argv[2];
if(mode==="apply"){
 const batch=Number(process.argv[3]),size=Number(process.argv[4]);let changed=0,skipped=0,foreign=0;
 for(const name of names.slice(batch*size,(batch+1)*size)){
  const path=join(root,name);let before:number,text:string;
  try{before=statSync(path).mtimeMs;text=readFileSync(path,"utf8");}catch{continue;}
  if(!owned.test(text))continue;
  const out=convert(path,text);if(out===text)continue;
  const check=ts.createSourceFile(path,out,ts.ScriptTarget.ESNext,true);
  if((check as unknown as {parseDiagnostics:readonly unknown[]}).parseDiagnostics.length>0){console.log("syntax error after unwrap, skipped",name);foreign++;continue;}
  if(statSync(path).mtimeMs!==before||readFileSync(path,"utf8")!==text){console.log("changed meanwhile, skipped",name);skipped++;continue;}
  writeFileSync(path,out);changed++;
 }
 console.log("batch",batch,"changed",changed,"skipped",skipped,"refused",foreign);
}else if(mode==="report"){
 for(const name of names){
  let text:string;try{text=readFileSync(join(root,name),"utf8");}catch{continue;}
  if(!/\bpython\b/u.test(text))continue;
  const source=ts.createSourceFile(name,text,ts.ScriptTarget.ESNext,true);
  const visit=(node:ts.Node):void=>{
   const hit=(ts.isIfStatement(node)&&/\bpython\b/u.test(node.expression.getText(source)))||
    (ts.isConditionalExpression(node)&&/\bpython\b/u.test(node.condition.getText(source)))||
    (ts.isBinaryExpression(node)&&(node.operatorToken.kind===ts.SyntaxKind.AmpersandAmpersandToken||node.operatorToken.kind===ts.SyntaxKind.QuestionQuestionToken)&&/^python$/u.test(node.left.getText(source)));
   if(hit){const{line}=source.getLineAndCharacterOfPosition(node.getStart(source));console.log(name+":"+(line+1)+": "+node.getText(source).slice(0,150).replace(/\n/gu," "));}
   ts.forEachChild(node,visit);
  };
  visit(source);
 }
}
