import {test, expect} from "bun:test";
import {readFileSync} from "node:fs";
import {parse} from "smol-toml";
import Ajv from "ajv";
import schema from "../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧬️schema/🔣️.json";
import site from "../../🌐️site/🔣️.json";
import contribution from "../../🧬️schema/🔣️.json";
import fixture from "./🔣️.json";
test("IFC site and native playground declare the same editor",()=>{
 const manifest=parse(readFileSync(fixture.manifest,"utf8")) as any;
 const row=manifest.package.metadata.semio.playground.find((row:any)=>row.variant===fixture.variant);
 expect(row.app).toBe(fixture.app);
 expect(row.devContribution).toBe(fixture.contribution);
 const composition=JSON.parse(readFileSync(fixture.composition,"utf8"));
 expect(composition.playgrounds.find((item:any)=>item.variant===fixture.variant).devContribution).toBe(fixture.contribution);
 expect(contribution.ownerRoot).toBe(fixture.owner);
 expect(site.editors.map(editor=>editor.variant)).toEqual([fixture.variant]);
 const validate=new Ajv({strict:false}).compile(schema);
 expect(validate(site)).toBe(true);
 for(const name of [site.icon,...site.editors.map(editor=>editor.picture)]) expect(readFileSync(new URL("../../🌐️site/"+name,import.meta.url),"utf8")).toMatch(/role="img"[^>]*aria-labelledby="title[\s\S]*<title id="title">[^<]+<\/title>/u);
});

test("document component has an admitted unique installation identity",()=>{
 const manifest=parse(readFileSync(fixture.documentsManifest,"utf8")) as any;
 const value=manifest.package.metadata.semio["deployment-directory"] as string;
 const contract=JSON.parse(readFileSync(fixture.installationSchema,"utf8"));
 const validate=new Ajv({strict:false}).compile(contract);
 expect(value).toBe("📑️stdio-documents");
 expect(validate(value)).toBe(true);
});
