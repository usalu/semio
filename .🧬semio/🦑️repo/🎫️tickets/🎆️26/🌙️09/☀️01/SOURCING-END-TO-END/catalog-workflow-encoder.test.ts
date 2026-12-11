import { expect, test } from "bun:test";
import Ajv from "ajv";
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import TOML from "@iarna/toml";
import snapshot from "./catalog-workflow.json" with {type:"json"};
import schema from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔁️workflow/🗿️artifacts/🔁️workflow/🧬️schema/📸️snapshot/🔣️.json" with {type:"json"};
import nativeCatalog from "../../../../../../../✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🦀️catalog.json" with {type:"json"};

test("neutral workflow is a valid Sourcing to Puzzle topology with declared archive references",()=>{
 expect(new Ajv({strict:false}).validate(schema,snapshot)).toBe(true);
 expect(snapshot.graph.nodes.map(({id,pluginId,appId,artifactRef})=>({id,pluginId,appId,artifactRef}))).toEqual([
  {id:"sourcing",pluginId:"sourcing",appId:"s.sourcing.curation@1/*#editor",artifactRef:"artifacts/sourcing"},
  {id:"puzzle",pluginId:"puzzle",appId:"s.puzzle.puzzle3d@1/*#editor",artifactRef:"artifacts/puzzle"},
 ]);
 const [edge]=snapshot.graph.edges;expect(edge).toMatchObject({sourceNodeId:"sourcing",sourcePortId:"sourcing:catalog:out:out",targetNodeId:"puzzle",targetPortId:"puzzle:kit:in:in",contract:{kindId:"kit.catalog",wire:{kind:"document",schema:"kit.catalog"}}});
 for(const node of snapshot.graph.nodes)expect(nativeCatalog.plugins.filter(row=>row.pluginId===node.pluginId)).toHaveLength(1);
});

test("ticket encoder names real owner crates and keeps its output in the ticket",()=>{
 const dir=join(import.meta.dir,"catalog-workflow-encoder"),manifest=TOML.parse(readFileSync(join(dir,"Cargo.toml"),"utf8")) as any;
 const names=["semio-os-run","semio-framework-artifact-workflow-workflow","semio-framework-pack-json","semio-os-kernel","semio-framework-async","semio-framework-pack","semio-framework-value","semio-framework-artifact-workflow-run","semio-s-artifact-sourcing-curation-schema","semio-s-artifact-puzzle-3d-editor-snapshot","semio-s-artifact-puzzle-3d-mutations","semio-s-artifact-stdio-semio-kit","semio-s-artifact-stdio-semio-kit-member","semio-os-store-text-io","semio-os-store-space","semio-framework-artifact-reference"];
 expect(Object.keys(manifest.dependencies).sort()).toEqual(names.sort());
 for(const name of names)expect(existsSync(join(resolve(dir,manifest.dependencies[name].path),"Cargo.toml")),name).toBe(true);
 expect(resolve(dir,manifest.bin[0].path)).toBe(join(import.meta.dir,"catalog-workflow-encode.rs"));
});

 test("isolated Puzzle genesis workflow has the authentic optional port and no media edges",()=>{
 const genesis=JSON.parse(readFileSync(join(import.meta.dir,"catalog-puzzle-genesis.json"),"utf8"));
 expect(new Ajv({strict:false}).validate(schema,genesis)).toBe(true);
 expect(genesis.graph.nodes).toEqual([snapshot.graph.nodes.find(node=>node.id==="puzzle")]);
 expect(genesis.graph.nodes[0].inputs.every((port:any)=>!port.spec.required)).toBe(true);
 expect(genesis.graph.edges).toEqual([]);
 expect(genesis.input_bindings).toEqual([]);
 expect(genesis.parameter_bindings).toEqual([]);
 });


test("catalog archive member admission uses the registered history schema",()=>{
 const dir=join(import.meta.dir,"catalog-workflow-encoder"),manifest=TOML.parse(readFileSync(join(dir,"Cargo.toml"),"utf8")) as any;
 const member=join(dir,manifest.dependencies["semio-s-artifact-stdio-semio-kit-member"].path);
 const owner=TOML.parse(readFileSync(join(member,"Cargo.toml"),"utf8")) as any;
 const declaration=readFileSync(resolve(member,owner.lib.path),"utf8").match(/Kit\("([^"]+)", "([^"]+)", "([^"]+)", "([^"]+)"\)/u);
 expect(declaration?.slice(1)).toEqual(["s.stdio.semio","v1","kit","stdio.semio"]);
});
