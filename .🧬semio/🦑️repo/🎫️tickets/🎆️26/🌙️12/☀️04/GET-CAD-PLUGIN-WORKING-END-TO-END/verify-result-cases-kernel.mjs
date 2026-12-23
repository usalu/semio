import { createRequire } from "node:module";
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
const require = createRequire(join(process.cwd(), "✏️s/package.json"));
const entry = require.resolve("brepjs-opencascade");
const init = (await import(entry)).default;
const oc = await init({ wasmBinary: readFileSync(join(dirname(entry), "brepjs_single.wasm")), locateFile: (f) => join(dirname(entry), f) });
const fx = JSON.parse(readFileSync(process.argv[2], "utf8"));
const range = () => new oc.Message_ProgressRange_1();
const shape = (o) => {
  if (o.kind === "box") return new oc.BRepPrimAPI_MakeBox_3(new oc.gp_Pnt_3(...o.origin), ...o.extent).Shape();
  const r = o.extent[0] / 2;
  const axis = new oc.gp_Ax2_4(new oc.gp_Pnt_3(o.origin[0] + r, o.origin[1] + r, o.origin[2]), new oc.gp_Dir_5(0, 0, 1));
  return new oc.BRepPrimAPI_MakeCylinder_3(axis, r, o.extent[2]).Shape();
};
const measure = (s) => {
  const props = new oc.GProp_GProps_1();
  oc.BRepGProp.VolumeProperties_1(s, props, false, false, false);
  let parts = 0;
  for (const e = new oc.TopExp_Explorer_2(s, oc.TopAbs_ShapeEnum.TopAbs_SOLID, oc.TopAbs_ShapeEnum.TopAbs_SHAPE); e.More(); e.Next()) parts++;
  return { volume: props.Mass(), parts };
};
const run = { "solid.union": "BRepAlgoAPI_Fuse_3", "solid.intersection": "BRepAlgoAPI_Common_3", "solid.difference": "BRepAlgoAPI_Cut_3" };
let agree = 0, total = 0;
for (const c of fx.cases.filter((c) => run[c.action] && c.expect.volume !== undefined)) {
  const ids = Object.values(c.params).flat();
  const op = new oc[run[c.action]](shape(fx.scene[ids[0]]), shape(fx.scene[ids[1]]), range());
  const got = measure(op.Shape());
  total++;
  if (Math.abs(got.volume - c.expect.volume) < 1e-6 && got.parts === c.expect.parts) agree++;
  else console.log("differs:", c.name, got, "expected", c.expect.volume, c.expect.parts);
}
console.log(`${agree}/${total} boolean closed forms reproduced by OpenCASCADE (volume and solid count)`);
