import ts from "typescript";
import {readFileSync,writeFileSync} from "node:fs";
const skipped:string[]=[];
for(const file of process.argv.slice(2)){
 const text=readFileSync(file,"utf8"),source=ts.createSourceFile(file,text,ts.ScriptTarget.Latest,true);
 const edits:{at:number;end:number;text:string}[]=[];
 const visit=(node:ts.Node):void=>{
  if(ts.isConstructorDeclaration(node)&&node.body){
   const props=node.parameters.filter(p=>ts.canHaveModifiers(p)&&ts.getModifiers(p)?.some(m=>[ts.SyntaxKind.PublicKeyword,ts.SyntaxKind.PrivateKeyword,ts.SyntaxKind.ProtectedKeyword,ts.SyntaxKind.ReadonlyKeyword].includes(m.kind)));
   if(props.length){
    const indent=/[ \t]*$/u.exec(text.slice(0,node.getStart()))![0];
    const fields:string[]=[],assigns:string[]=[];
    let ok=true;
    for(const p of props){
     const mods=ts.getModifiers(p)!.filter(m=>m.kind!==ts.SyntaxKind.PublicKeyword).map(m=>m.getText()).join(" ");
     const name=p.name.getText();
     if(!ts.isIdentifier(p.name)||!p.type){ok=false;skipped.push(`${file}: ${name}`);break;}
     fields.push(`${indent}${mods?mods+" ":""}${name}${p.questionToken?"?":""}: ${p.type.getText()};`);
     assigns.push(`this.${name}=${name};`);
     edits.push({at:p.getStart(),end:ts.getModifiers(p)!.at(-1)!.getEnd()+1,text:""});
    }
    if(ok){
     edits.push({at:node.getStart(),end:node.getStart(),text:fields.join("\n")+"\n"+indent});
     const first=node.body.statements.find(s=>ts.isExpressionStatement(s)&&ts.isCallExpression(s.expression)&&s.expression.expression.kind===ts.SyntaxKind.SuperKeyword);
     const where=first?first.getEnd():node.body.getStart()+1;
     edits.push({at:where,end:where,text:(first?" ":" ")+assigns.join("")});
    }else edits.length=0;
   }
  }
  ts.forEachChild(node,visit);
 };
 visit(source);
 if(!edits.length)continue;
 edits.sort((a,b)=>b.at-a.at||b.end-a.end);
 let out=text;for(const e of edits)out=out.slice(0,e.at)+e.text+out.slice(e.end);
 writeFileSync(file,out);console.log("rewrote",file);
}
if(skipped.length)console.log("SKIPPED\n"+skipped.join("\n"));
