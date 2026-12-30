/** 🔌️ The TypeScript parser behind `MemberFactsV1`: imports, re-exports, and of the top-level statements only the expressions that are evaluated on every load. Bodies of functions, classes, branches, loops, `try`, the right sides of `&&`, `||`, `??`, both arms of `?:` and `typeof` are left out. The compiler is given, the one of the examined checkout.
 * @see ../🟦️.ts */
import type * as TS from "typescript";
import type{MemberChainV1,MemberFactsV1,MemberImportV1,MemberLinkV1,MemberPatternV1,MemberStepV1}from"../🟦️.ts";

/** 🔬️ Binds the parser to a compiler. */
export function memberFactsV1(ts:typeof TS):(path:string,text:string)=>MemberFactsV1{
 const transparent=(node:TS.Expression):TS.Expression=>ts.isParenthesizedExpression(node)||ts.isAsExpression(node)||ts.isNonNullExpression(node)||ts.isSatisfiesExpression(node)||ts.isTypeAssertionExpression(node)?transparent(node.expression):node;
 const literal=(node:TS.Node|undefined):string|null=>node===undefined?null:ts.isStringLiteralLike(node)?node.text:ts.isNumericLiteral(node)?String(Number(node.text)):null;
 const propertyName=(node:TS.PropertyName|TS.BindingName):string|null=>ts.isIdentifier(node)?node.text:ts.isComputedPropertyName(node)?literal(node.expression):literal(node);
 const rootOf=(node:TS.Expression):string|undefined=>{const inner=transparent(node);return ts.isIdentifier(inner)?inner.text:ts.isPropertyAccessExpression(inner)||ts.isElementAccessExpression(inner)?rootOf(inner.expression):undefined;};
 return(path,text)=>{
  const source=ts.createSourceFile(path,text,ts.ScriptTarget.Latest,true,path.endsWith("x")?ts.ScriptKind.TSX:ts.ScriptKind.TS);
  const imports:MemberImportV1[]=[],stars:string[]=[],steps:MemberStepV1[]=[],mutated=new Set<string>(),values=new Set<string>();
  const lineOf=(node:TS.Node):number=>source.getLineAndCharacterOfPosition(node.getStart(source)).line+1;
  const scan=(node:TS.Node):void=>{
   if(ts.isImportDeclaration(node)||ts.isTypeNode(node)&&!ts.isExpressionWithTypeArguments(node)||ts.isInterfaceDeclaration(node)||ts.isTypeAliasDeclaration(node))return;
   if(ts.isIdentifier(node)){
    const parent=node.parent;
    if(!(ts.isPropertyAccessExpression(parent)&&parent.name===node)&&!(ts.isPropertyAssignment(parent)&&parent.name===node)&&!(ts.isBindingElement(parent)&&parent.propertyName===node))values.add(node.text);
    return;
   }
   let written:TS.Expression|undefined;
   if(ts.isBinaryExpression(node)&&node.operatorToken.kind>=ts.SyntaxKind.FirstAssignment&&node.operatorToken.kind<=ts.SyntaxKind.LastAssignment)written=node.left;
   else if(ts.isDeleteExpression(node))written=node.expression;
   else if((ts.isPrefixUnaryExpression(node)||ts.isPostfixUnaryExpression(node))&&(node.operator===ts.SyntaxKind.PlusPlusToken||node.operator===ts.SyntaxKind.MinusMinusToken))written=node.operand;
   else if(ts.isCallExpression(node)&&ts.isPropertyAccessExpression(node.expression)){
    const name=node.expression.name.text,object=node.expression.expression.getText(source);
    if((object==="Object"||object==="Reflect")&&/^(assign|defineProperty|defineProperties|setPrototypeOf|set|deleteProperty)$/u.test(name))written=node.arguments[0];
    else if(/^(push|pop|shift|unshift|splice|sort|reverse|fill|copyWithin|set|add|delete)$/u.test(name))written=node.expression.expression;
   }
   const root=written===undefined?undefined:rootOf(written);
   if(root!==undefined&&!ts.isIdentifier(transparent(written!))||root!==undefined&&ts.isCallExpression(node))mutated.add(root);
   ts.forEachChild(node,scan);
  };
  const chainOf=(node:TS.Expression):MemberChainV1|null=>{
   const links:MemberLinkV1[]=[];
   let at=transparent(node);
   while(ts.isPropertyAccessExpression(at)||ts.isElementAccessExpression(at)){
    const key=ts.isPropertyAccessExpression(at)?at.name.text:literal(at.argumentExpression);
    links.unshift({key,optional:at.questionDotToken!==undefined,chained:ts.isOptionalChain(at),line:lineOf(ts.isPropertyAccessExpression(at)?at.name:at.argumentExpression),of:at.expression.getText(source),read:at.getText(source)});
    at=transparent(at.expression);
   }
   return ts.isIdentifier(at)?{root:at.text,links,call:null}:null;
  };
  const visit=(node:TS.Expression):MemberChainV1|null=>{
   const inner=transparent(node);
   if(ts.isIdentifier(inner))return{root:inner.text,links:[],call:null};
   if(ts.isPropertyAccessExpression(inner)||ts.isElementAccessExpression(inner)){
    const chain=chainOf(inner);
    if(chain!==null)steps.push({chain,bind:null});
    else{visit(inner.expression);return null;}
    if(ts.isElementAccessExpression(inner)&&!ts.isOptionalChain(inner))visit(inner.argumentExpression);
    return chain;
   }
   if(ts.isCallExpression(inner)||ts.isNewExpression(inner)){
    const chain=chainOf(inner.expression),optional=ts.isCallExpression(inner)&&inner.questionDotToken!==undefined,chained=ts.isOptionalChain(inner);
    if(chain!==null)steps.push({chain:{...chain,call:{optional,chained,line:lineOf(inner),of:inner.expression.getText(source)}},bind:null});
    else visit(inner.expression);
    if(!chained)for(const argument of inner.arguments??[])visit(argument);
   }else if(ts.isBinaryExpression(inner)){
    const operator=inner.operatorToken.kind;
    if(operator===ts.SyntaxKind.EqualsToken){visit(inner.right);return null;}
    visit(inner.left);
    if(operator!==ts.SyntaxKind.AmpersandAmpersandToken&&operator!==ts.SyntaxKind.BarBarToken&&operator!==ts.SyntaxKind.QuestionQuestionToken&&!(operator>=ts.SyntaxKind.FirstAssignment&&operator<=ts.SyntaxKind.LastAssignment))visit(inner.right);
   }else if(ts.isConditionalExpression(inner))visit(inner.condition);
   else if(ts.isArrayLiteralExpression(inner))for(const element of inner.elements)visit(element);
   else if(ts.isObjectLiteralExpression(inner))for(const property of inner.properties){
    if(property.name!==undefined&&ts.isComputedPropertyName(property.name))visit(property.name.expression);
    if(ts.isPropertyAssignment(property))visit(property.initializer);else if(ts.isSpreadAssignment(property))visit(property.expression);
   }
   else if(ts.isSpreadElement(inner)||ts.isAwaitExpression(inner)||ts.isVoidExpression(inner))visit(inner.expression);
   else if(ts.isPrefixUnaryExpression(inner))visit(inner.operand);
   else if(ts.isTemplateExpression(inner))for(const span of inner.templateSpans)visit(span.expression);
   return null;
  };
  const patternOf=(name:TS.BindingName):MemberPatternV1=>ts.isIdentifier(name)?{name:name.text}:{line:lineOf(name),elements:([...name.elements] as TS.ArrayBindingElement[]).flatMap((element,index)=>ts.isBindingElement(element)?[{key:element.dotDotDotToken!==undefined?null:ts.isArrayBindingPattern(name)?String(index):propertyName(element.propertyName??element.name),pattern:patternOf(element.name),defaulted:element.initializer!==undefined}]:[])};
  for(const statement of source.statements){
   if(ts.isImportDeclaration(statement)){
    const clause=statement.importClause,specifier=literal(statement.moduleSpecifier);
    if(clause===undefined||clause.isTypeOnly||specifier===null)continue;
    const add=(form:MemberImportV1["form"],name:string,local:TS.Identifier):void=>{imports.push({specifier,line:lineOf(local),form,name,local:local.text,used:false});};
    if(clause.name)add("default","default",clause.name);
    const named=clause.namedBindings;
    if(named&&ts.isNamespaceImport(named))add("namespace","*",named.name);
    else if(named)for(const element of named.elements)if(!element.isTypeOnly)add("named",(element.propertyName??element.name).text,element.name);
   }else if(ts.isExportDeclaration(statement)){
    const specifier=literal(statement.moduleSpecifier),clause=statement.exportClause;
    if(specifier===null||statement.isTypeOnly)continue;
    if(clause===undefined)stars.push(specifier);
    else if(ts.isNamedExports(clause))for(const element of clause.elements)if(!element.isTypeOnly)imports.push({specifier,line:lineOf(element),form:"reexport",name:(element.propertyName??element.name).text,local:"",used:true});
   }else if(ts.isVariableStatement(statement)){
    const constant=(statement.declarationList.flags&ts.NodeFlags.Const)!==0;
    if(ts.getModifiers(statement)?.some(modifier=>modifier.kind===ts.SyntaxKind.DeclareKeyword))continue;
    for(const declaration of statement.declarationList.declarations){
     const chain=declaration.initializer===undefined?null:visit(declaration.initializer);
     const read=chain===null?-1:steps.findIndex(step=>step.chain===chain),step={chain:constant?chain:null,bind:patternOf(declaration.name)};
     if(read>=0&&constant)steps[read]=step;else steps.push(step);
    }
   }else if(ts.isExpressionStatement(statement)||ts.isExportAssignment(statement)||ts.isThrowStatement(statement))visit(statement.expression);
   else if(ts.isIfStatement(statement))visit(statement.expression);
   else if(ts.isSwitchStatement(statement))visit(statement.expression);
   else if(ts.isForOfStatement(statement))visit(statement.expression);
   else if(ts.isClassDeclaration(statement)){
    for(const clause of statement.heritageClauses??[])if(clause.token===ts.SyntaxKind.ExtendsKeyword)for(const type of clause.types){
     const chain=chainOf(type.expression);
     if(chain!==null)steps.push({chain:{...chain,call:{optional:false,chained:false,line:lineOf(type),of:type.expression.getText(source)}},bind:null});
    }
   }
  }
  scan(source);
  return{imports:imports.map(item=>item.form==="reexport"?item:{...item,used:values.has(item.local)}),stars,steps,mutated:[...mutated]};
 };
}
