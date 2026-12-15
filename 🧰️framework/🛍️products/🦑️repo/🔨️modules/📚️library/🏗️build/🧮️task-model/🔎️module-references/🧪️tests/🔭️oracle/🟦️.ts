import ts from "typescript";

/** 🔭️ The TypeScript compiler oracle of the optional-import rule: how often each specifier is imported as `import("x").catch(callback)` with a callback that does not rethrow (a `throw` outside a nested `.catch(...)`).
 * @see ../../🟦️.ts `optionalModuleSpecifiersV1` */
export const guardedImports=(source:string):Map<string,number>=>{
 const syntax=ts.createSourceFile("engine.ts",source,ts.ScriptTarget.Latest,false),counts=new Map<string,number>();
 const rethrows=(node:ts.Node):boolean=>ts.isThrowStatement(node)||!(ts.isCallExpression(node)&&ts.isPropertyAccessExpression(node.expression)&&node.expression.name.text==="catch")&&ts.forEachChild(node,child=>rethrows(child)||undefined)===true;
 const visit=(node:ts.Node):void=>{
  if(ts.isCallExpression(node)&&ts.isPropertyAccessExpression(node.expression)&&node.expression.name.text==="catch"){
   const target=node.expression.expression;
   if(ts.isCallExpression(target)&&target.expression.kind===ts.SyntaxKind.ImportKeyword&&target.arguments.length===1&&ts.isStringLiteralLike(target.arguments[0]!)&&!node.arguments.some(rethrows))counts.set(target.arguments[0].text,(counts.get(target.arguments[0].text)??0)+1);
  }
  ts.forEachChild(node,visit);
 };
 visit(syntax);return counts;
};
