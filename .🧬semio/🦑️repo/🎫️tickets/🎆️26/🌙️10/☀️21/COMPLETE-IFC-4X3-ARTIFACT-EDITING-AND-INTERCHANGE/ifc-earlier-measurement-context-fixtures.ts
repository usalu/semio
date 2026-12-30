import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import res from "./ifc-earlier-measurement-context-cases.json";

type Edition = (typeof res.editions)[number];

export function contextualIfc(row: Edition, variant: string): string {
  let source = readFileSync(row.fixture, "utf8");
  if (variant === "single-root") return source;
  const pattern = (id: number) => new RegExp("^#" + id + "\\s*=.*$", "mu");
  function instance(id: number, patch: (line: string) => string) {
    const field = pattern(id);
    assert.ok(field.test(source), String(id));
    source = source.replace(field, patch);
  }
  function append(records: string[]) {
    const end = /ENDSEC;\s*END-ISO-10303-21;\s*$/u;
    assert.ok(end.test(source));
    source = source.replace(end, (last) => records.join("\n") + "\n" + last);
  }
  function declare(id: number) {
    instance(row.project, line => {
      const expected = "(#" + row.root + ")";
      assert.equal(line.split(expected).length, 2);
      return line.replace(expected, "(#" + row.root + ",#" + id + ")");
    });
  }
  assert.doesNotMatch(source, /^#910[0-3]\s*=/mu);
  if (variant === "duplicate-root") {
    declare(row.root);
    return source;
  }
  if (variant === "direct-subcontext") {
    declare(row.body);
    return source;
  }
  if (variant === "missing-root") {
    declare(9102);
    return source;
  }
  if (variant === "extra-plan") {
    declare(9102);
    append([
      "#9100=IFCCARTESIANPOINT((0.,0.));",
      "#9101=IFCAXIS2PLACEMENT2D(#9100,$);",
      "#9102=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Plan',2,0.01,#9101,$);",
    ]);
    return source;
  }

  const otherFrame = [
    "#9100=IFCCARTESIANPOINT((1000.,0.,0.));",
    "#9101=IFCAXIS2PLACEMENT3D(#9100,$,$);",
    "#9102=IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,0.01,#9101,$);",
  ];
  if (variant === "unbound-shape") {
    instance(row.body, line => {
      const link = ",#" + row.root + ",";
      assert.equal(line.split(link).length, 2);
      return line.replace(link, ",#9102,");
    });
    append(otherFrame);
    return source;
  }

  assert.equal(variant, "different-shape-frame");
  declare(9102);
  const shape = row.edition === "IFC4" ? 28 : 64;
  const owner = row.edition === "IFC4" ? 29 : 178;
  const original = source.match(pattern(shape))?.[0];
  assert.ok(original);
  const newShape = original.replace(/^#\d+/u, "#9103").replace("IFCSHAPEREPRESENTATION(#" + row.body + ",", "IFCSHAPEREPRESENTATION(#9102,");
  assert.match(newShape, /IFCSHAPEREPRESENTATION\(#9102,/u);
  instance(owner, line => {
    const list = "(#" + shape + ")";
    assert.equal(line.split(list).length, 2);
    return line.replace(list, "(#" + shape + ",#9103)");
  });
  append([...otherFrame, newShape]);
  return source;
}
