/** 🧭️ Checks the Forms component workspace and deployment through the repository ownership and planning APIs. */
import {expect,test} from "bun:test";
import {parse as parseToml} from "@iarna/toml";
import {readFileSync} from "node:fs";
import {join,resolve} from "node:path";
import {cargoWorkspaceForManifest,cargoDeclaredPackageSelectionsV1,cargoWorkspaceDeclaresMemberV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🗂️workspaces/🦀️cargo/🟦️.ts";
import {componentPassPlanV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🟦️.ts";
import {declaredComponentDeploymentDirectoryV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📇️catalog/🚚️deployment/🟦️.ts";
import {runtimeParseTomlV1} from "../../../../../../../🧰️framework/📦️packages/🟦️typescript/⚙️runtime/📄️parse/🟦️.ts";
import fixture from "./forms-workspace-ownership.json" with {type:"json"};

const root=resolve(import.meta.dir,"../../../../../../..");
const manifest=(dir:string)=>join(dir,"📦️packages/🦀️rust/Cargo.toml");
const doc=(path:string)=>runtimeParseTomlV1(readFileSync(join(root,path),"utf8")) as any;

test("Forms and Sourcing resolve their own component workspaces and Forms stays deployable",()=>{
 const formsWorkspace=join(fixture.forms,"Cargo.toml"),sourceWorkspace=join(fixture.sourcing,"Cargo.toml");
 const formPaths=[manifest(fixture.forms),manifest(join(fixture.forms,"🧩️component"))];
 const sourcePaths=[manifest(fixture.sourcing),manifest(join(fixture.sourcing,"🧩️component"))];
 for(const path of formPaths)expect(cargoWorkspaceForManifest(root,path).manifest).toBe(formsWorkspace);
 for(const path of sourcePaths)expect(cargoWorkspaceForManifest(root,path).manifest).toBe(sourceWorkspace);
 expect(cargoDeclaredPackageSelectionsV1(root,formPaths[0]!,fixture.formsPackages)?.map(row=>row.name).sort()).toEqual([...fixture.formsPackages].sort());
 expect(cargoDeclaredPackageSelectionsV1(root,sourcePaths[0]!,fixture.sourcingPackages)?.map(row=>row.name).sort()).toEqual([...fixture.sourcingPackages].sort());
 const parent=doc(join(fixture.hub,"Cargo.toml")).workspace;
 expect(parent.exclude).toContain("🧩️compositions/📋️forms");
 expect(parent.exclude).toContain("🧩️compositions/🪵️sourcing");
 for(const path of formPaths)expect(cargoWorkspaceDeclaresMemberV1(readFileSync(join(root,fixture.hub,"Cargo.toml"),"utf8"),path.slice(fixture.hub.length+1,-"/Cargo.toml".length))).toBe(false);
 const component=doc(formPaths[1]!),metadata=component.package.metadata;
 const oracle=parseToml(readFileSync(join(root,formPaths[1]!),"utf8")) as any;
 expect(oracle.package.metadata).toEqual(metadata);
 const sourceOracle=parseToml(readFileSync(join(root,sourceWorkspace),"utf8")) as any;
 expect(sourceOracle.workspace.members).toEqual(doc(sourceWorkspace).workspace.members);
 expect(metadata.component.package).toBe(fixture.component);
 expect(metadata.semio["component-kind"]).toBe("plugin");
 expect(declaredComponentDeploymentDirectoryV1(readFileSync(join(root,formPaths[1]!),"utf8"))).toBe(fixture.deployment);
 expect(metadata.semio.playground[0]).toMatchObject({variant:fixture.playground.variant,app:fixture.playground.app,ports:{react:fixture.playground.react,wgpu:fixture.playground.wgpu}});
 const packageName=fixture.formsPackages[1]!,inventory=[{manifest:join(root,formsWorkspace),packages:[packageName],manifests:{[packageName]:join(root,formPaths[1]!)},pluginIds:{[packageName]:"forms"}}];
 const plan=componentPassPlanV1(root,new Set(["forms"]),"release",inventory);
 expect(plan.passes).toHaveLength(1);
 expect(plan.passes[0]).toMatchObject({manifest:join(root,formsWorkspace),target:"wasm32-wasip2",packages:[{name:packageName,manifest:join(root,formPaths[1]!)}]});
});
