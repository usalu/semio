import {test, expect} from "bun:test";
import {Database} from "bun:sqlite";
import {readFileSync} from "node:fs";
import Ajv2020 from "ajv/dist/2020";
import rows from "./raster-scoped-svg-draft.json";
import schema from "./raster-scoped-svg-draft.schema.json";

test("scoped drawing registration preserves Raster routes and canonical SVG identity", () => {
 expect(new Ajv2020().compile(schema)(rows)).toBe(true);
 using db = new Database(":memory:");
 const difference = db.query("SELECT value FROM json_each(?1) EXCEPT SELECT value FROM json_each(?2)");
 expect(difference.all(JSON.stringify(rows.scopedDrawingExport),JSON.stringify(rows.drawingExport))).toEqual([]);
 expect(difference.all(JSON.stringify(rows.drawingExport),JSON.stringify(rows.scopedDrawingExport))).toEqual([{value:"dxf"},{value:"png"}]);
 for (const format of ["dwg","svg","png","json"]) expect(rows.rasterImports).toContain(format);
 for (const format of ["svg","pdf","png","json"]) expect(rows.rasterExports).toContain(format);
 const patch = readFileSync(new URL("./raster-scoped-svg-draft.patch",import.meta.url),"utf8");
 expect(patch).toContain("ENTRY.get_or_init(semio_plugin::serializer_entry_of::<SemioDrawingToSvg>)");
 expect(patch).toContain("compose: svg.compose");
 expect(patch).toContain("std::slice::from_ref(semio_s_artifact_stdio_semio_drawing_svg_export::composer_entry())");
 expect(patch).toContain("(semio_s_artifact_stdio_semio_drawing_import::CONVERSION.register)()");
});
