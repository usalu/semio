import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import fixture from "./forms-xlsx-command-route.json";

test("command exchange uses the exact physical XLSX codec owner", () => {
 const parse = (path: string) => Bun.TOML.parse(readFileSync(path, "utf8")) as any;
 const command = parse(fixture.command), exchange = parse(fixture.exchange), leaf = parse(fixture.leaf);
 expect(command.dependencies["semio-s-artifact-stdio-xlsx-base"]).toBeUndefined();
 expect(command.dependencies["semio-s-artifact-stdio-xlsx-base-model"]).toBeUndefined();
 expect(exchange.dependencies["semio-s-artifact-stdio-xlsx-base"]).toBeUndefined();
 const input = exchange.dependencies["semio-s-artifact-stdio-xlsx-base-io"];
 expect(resolve(dirname(fixture.exchange), input.path, "Cargo.toml")).toBe(resolve(fixture.leaf));
 expect(leaf.package.name).toBe("semio-s-artifact-stdio-xlsx-base-io");
 const source = readFileSync(fixture.exporter,"utf8"), composer = readFileSync(fixture.composerRoot,"utf8"), codec = readFileSync(fixture.leafRoot,"utf8");
 expect(source).toContain("semio_s_artifact_stdio_xlsx_base_io::standards::v_ecma_376::subsets::base::io::export::serializers::encode_xlsx(&snapshot)");
 expect(composer).toContain("pub use semio_s_artifact_stdio_xlsx_base_io::standards::v_ecma_376::subsets::base::io;");
 expect(codec).toContain("pub mod serializers");
});
