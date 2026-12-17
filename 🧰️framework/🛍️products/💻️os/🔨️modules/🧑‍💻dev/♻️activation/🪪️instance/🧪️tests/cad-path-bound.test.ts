import { test, expect } from "bun:test";
import { Database } from "bun:sqlite";
import Ajv from "ajv";
import { join } from "node:path";
import fixture from "./🧫️fixtures/cad-path-bound.json" with { type: "json" };
import { serveInstanceLayoutV1, serveInstanceRootsV1, serveInstanceEnvironmentV1, assertServeInstancePathV1 } from "../🟦️.ts";

test("held CAD component paths fit the browser inventory bound", () => {
 const schema={type:"object",required:["workspace","owner","variant","digest","component","file","maximum"],additionalProperties:false,properties:{workspace:{type:"string"},owner:{type:"string"},variant:{type:"string"},digest:{type:"string",pattern:"^[a-f0-9]{64}$"},component:{type:"string"},file:{type:"string"},maximum:{const:256}}};
 expect(new Ajv().validate(schema,fixture)).toBe(true);
 const cut={version:1 as const,sourceDigest:fixture.digest}, layout=serveInstanceLayoutV1(fixture.workspace,fixture.owner,fixture.variant,"prototype",cut);
 expect(serveInstanceRootsV1(fixture.workspace,"prototype",serveInstanceEnvironmentV1(layout),cut)).toEqual({moduleRoot:layout.modules,activationRoot:layout.activation,extensionsRoot:layout.extensions});
 const db=new Database(":memory:"); db.run("PRAGMA encoding = \"UTF-16le\"");
 for(const root of [layout.modules,layout.extensions]) { const path=join(root,fixture.component,fixture.file); const result=db.query("select length(cast(? as blob)) / 2 <= ? as fits").get(path,fixture.maximum) as {fits:number}; expect(result.fits).toBe(1); expect(path.length).toBeLessThanOrEqual(fixture.maximum); }
 db.close();
});

test("publication rejects a final path outside the inventory grant", () => {
 expect(() => assertServeInstancePathV1("/" + "x".repeat(255))).not.toThrow();
 expect(() => assertServeInstancePathV1("/" + "x".repeat(256))).toThrow("path grant");
});
