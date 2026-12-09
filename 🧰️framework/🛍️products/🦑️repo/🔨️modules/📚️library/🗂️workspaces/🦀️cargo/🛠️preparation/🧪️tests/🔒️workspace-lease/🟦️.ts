/** 🔒️ Contract: the exclusive custody of a Cargo preparation is named by the workspace that owns the selected manifest (the repository workspace included) or by the whole checkout when a recipe must run or a batch holds every selection; the names equal the language-agnostic vectors.
 * @see ../../🟦️.ts `cargoPreparationResourceV1`
 * @see ./🪢️overlap/🟦️.ts the overlap of two workspaces under the real leases */
import {expect,test} from "bun:test";
import {mkdirSync,mkdtempSync} from "node:fs";
import {join} from "node:path";
import {cargoPreparationResourceV1} from "../../🟦️.ts";
import {writeLeaseCorpusV1} from "./🧰️corpus.ts";
import fixture from "./🔣️.json" with {type:"json"};

const corpus=():string=>{const output=process.env.SEMIO_TEST_ARTIFACT_DIR;if(!output)throw Error("SEMIO_TEST_ARTIFACT_DIR is required");mkdirSync(output,{recursive:true});const root=mkdtempSync(join(output,"workspace-lease-"));writeLeaseCorpusV1(root);return root;};

test("every vector names the lease resource of the owning workspace or of the checkout",()=>{
 const root=corpus();
 for(const row of fixture.resources)expect([row.id,cargoPreparationResourceV1(root,row.manifest,row.lock as "workspace"|"repository")]).toEqual([row.id,"cargo-preparation:"+root+row.suffix]);
});

test("two members of one workspace share its resource and two workspaces never do",()=>{
 const root=corpus(),name=(manifest:string)=>cargoPreparationResourceV1(root,manifest,"workspace");
 expect(name("kernel/Cargo.toml")).toBe(name("Cargo.toml"));
 expect(name("plugin/crate/Cargo.toml")).toBe(name("plugin/Cargo.toml"));
 expect(name("plugin/Cargo.toml")).not.toBe(name("Cargo.toml"));
});
