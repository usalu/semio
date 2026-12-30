import {test,expect} from "bun:test";
import {readFileSync} from "node:fs";
import ts from "typescript";
const fixture=JSON.parse(readFileSync(new URL("./browser-host-contract-cases.json",import.meta.url),"utf8"));
const root="🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/";
test("live host binds only declared document methods",()=>{
 const host=ts.createSourceFile("host.tsx",readFileSync(root+"📚️DocumentLibrary/🪝️shell/🟦️.tsx","utf8"),ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
 const producer=ts.createSourceFile("producer.tsx",readFileSync(root+"🏛️ShellHost/📤️document-transfer-tabs/🔶️scope/🟦️.tsx","utf8"),ts.ScriptTarget.Latest,true,ts.ScriptKind.TSX);
 let definition:ts.TypeAliasDeclaration|undefined, object:ts.ObjectLiteralExpression|undefined;
 function visitHost(n:ts.Node){if(ts.isTypeAliasDeclaration(n)&&n.name.text==="ShellDocumentHostV1")definition=n;ts.forEachChild(n,visitHost);} visitHost(host);
 function visitProducer(n:ts.Node){if(ts.isCallExpression(n)&&n.expression.getText(producer)==="documentLibraryViewV1.bind"){const arg=n.arguments[0];if(arg&&ts.isConditionalExpression(arg)&&ts.isObjectLiteralExpression(arg.whenTrue)) object=arg.whenTrue;}ts.forEachChild(n,visitProducer);}visitProducer(producer);
 expect(definition).toBeDefined();expect(object).toBeDefined();
 const declared=new Set<string>();function collect(n:ts.Node){if(ts.isMethodSignature(n)&&n.name&&ts.isIdentifier(n.name))declared.add(n.name.text);ts.forEachChild(n,collect);}collect(definition!);
 const provided=object!.properties.map(p=>p.name?.getText(producer)).filter((v):v is string=>!!v);
 expect(provided.filter(k=>!declared.has(k))).toEqual([]);
 for(const key of fixture.required)expect(provided).toContain(key);
 for(const key of fixture.removed)expect(provided).not.toContain(key);
});
