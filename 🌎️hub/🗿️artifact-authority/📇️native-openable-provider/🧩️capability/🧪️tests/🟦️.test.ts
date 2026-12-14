import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import Ajv from "ajv";
import TOML from "@iarna/toml";
import schema from "../🔣️.json" with {type:"json"};
import fixture from "./🔣️.json" with {type:"json"};
const read=(path:string)=>readFileSync(new URL(path,import.meta.url),"utf8");
test("full native capability keeps its exact existing provider dependencies together",()=>{
 expect(new Ajv({strict:true}).validate(schema,fixture)).toBe(true);
 const input=read("../../📦️packages/🦀️rust/Cargo.toml");
 const manifest=Bun.TOML.parse(input) as any;expect(manifest).toEqual(TOML.parse(input));
 const host=Bun.TOML.parse(read("../../../../📦️packages/🦀️rust/Cargo.toml")) as any,source=read("../../🦀️.rs"),db=new Database(":memory:");
 expect(manifest.features.default).toContain(fixture.feature);
 expect(manifest.features[fixture.feature].sort()).toEqual(fixture.dependencies.map(name=>"dep:"+name).sort());
 for(const name of fixture.dependencies)expect(manifest.dependencies[name]).toEqual({workspace:true,optional:true});
 expect(host.dependencies["semio-hub-native-openable"]).toEqual({workspace:true});
 expect(source.includes('#![cfg(feature = "full-native")]')).toBe(true);
 for(const required of ["preview_stdio_bindings","preview_gis_bindings","preview_vcs_bindings","validate_native_codec_artifact_kinds","validate_native_artifact_catalog_contributions","validate_native_artifact_catalog_dependency"])expect(source.includes(required)).toBe(true);
 for(const c of fixture.cases){const linked=Object.values(db.query("select ? or ?").get(Number(c.default),Number(c.explicit))!)[0]===1;const enabled=(c.default&&manifest.features.default.includes(fixture.feature))||c.explicit;expect(enabled).toBe(linked);expect(linked).toBe(c.linked);const active=enabled?manifest.features[fixture.feature].map((row:string)=>row.slice(4)).sort():[];expect(active).toEqual(c.linked?[...fixture.dependencies].sort():[]);}
 db.close();
});
