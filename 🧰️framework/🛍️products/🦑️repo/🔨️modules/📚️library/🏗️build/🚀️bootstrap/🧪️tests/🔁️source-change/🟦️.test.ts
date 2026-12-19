/** 🔁️ A bootstrap whose defining Source changed under its walk restarts from the new Source as often as the dependency install schema declares, and refuses only after the last restart.
 * @see ../../🟦️.ts BuildBootstrapSourceChangedErrorV1
 * @see ../../../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧬️schema/📥️install.json SourceOwnerBootstrapProtocol */
import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import ts from "typescript";
import install from "../../../../⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🧬️schema/📥️install.json" with {type:"json"};

const source=readFileSync(new URL("../../🟦️.ts",import.meta.url),"utf8");

test("the schema declares at least one restart and the refusal text is unchanged",async()=>{
 expect(install.$defs.SourceOwnerBootstrapProtocol.const.sourceChangeRestarts).toBeGreaterThanOrEqual(1);
 const module=await import("../../🟦️.ts");
 expect(new module.BuildBootstrapSourceChangedErrorV1().message).toBe("Build bootstrap defining Source changed");
});

test("the bootstrap owner restarts itself on that refusal with one restart less, and refuses when none is left",()=>{
 const tree=ts.createSourceFile("bootstrap.ts",source,ts.ScriptTarget.Latest,true),owner=tree.statements.find((node):node is ts.FunctionDeclaration=>ts.isFunctionDeclaration(node)&&node.name?.text==="ensureBuildEnvironmentV1");
 expect(owner?.body).toBeDefined();
 const text=owner!.body!.getText(tree);
 expect(text).toContain("instanceof BuildBootstrapSourceChangedErrorV1");
 expect(text).toContain("restarts??bootstrap.sourceChangeRestarts");
 expect(text).toContain("left<1)throw error");
 expect(text).toContain("requestedScope,left-1)");
 expect(text).not.toContain('new Error("Build bootstrap defining Source changed")');
});
