import{expect,test}from"bun:test";
import{readFileSync}from"node:fs";
import ts from"typescript";
import{ArtifactRelativePathChangedErrorV1,artifactRelativeRefusalV1}from"@semio-tech/framework-filesystem/observation/descriptor";

test("the real retry owner reports each bounded typed refusal without altering the retry",async()=>{
 const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8"),tree=ts.createSourceFile("retry.ts",source,ts.ScriptTarget.Latest,true),node=tree.statements.find((n):n is ts.FunctionDeclaration=>ts.isFunctionDeclaration(n)&&n.name?.text==="retryJavascriptDependencyBindingV1");if(!node)throw Error("Binding retry owner missing");
 const code=ts.transpileModule(node.getText(tree).replace(/^export /u,"")+";return retryJavascriptDependencyBindingV1;",{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText,retry=new Function("artifactRelativeRefusalV1",code)(artifactRelativeRefusalV1);
 let calls=0;const observed:{attempt:number;role:string;leaf:string}[]=[];
 await expect(retry(async()=>{calls++;throw new ArtifactRelativePathChangedErrorV1(calls===1?"parent":"child","leaf");},()=>{},(error:ArtifactRelativePathChangedErrorV1,attempt:number)=>observed.push({attempt,role:error.role,leaf:error.leaf}))).rejects.toThrow("Current exact relative path descriptor changed");
 expect(calls).toBe(2);expect(observed).toEqual([{attempt:1,role:"parent",leaf:"leaf"},{attempt:2,role:"child",leaf:"leaf"}]);
 calls=0;expect(await retry(async()=>{if(++calls===1)throw new ArtifactRelativePathChangedErrorV1("child","leaf");return 7;},()=>{},()=>{throw Error("broken reporter");})).toBe(7);expect(calls).toBe(2);
});
