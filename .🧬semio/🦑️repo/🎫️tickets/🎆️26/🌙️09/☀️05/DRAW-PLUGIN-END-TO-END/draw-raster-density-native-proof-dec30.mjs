import { readFile, writeFile } from "node:fs/promises";
const [modulePath, mountedPath, fixturePath, outputPath] = process.argv.slice(2);
const source = await readFile(modulePath, "utf8");
const fixture = JSON.parse(await readFile(fixturePath, "utf8"));
const constants = (await readFile(mountedPath, "utf8")).match(/^pub const (?:BASE|DETAIL)_RASTER_SIDE[^\n]+$/gm)?.map(line => line.replace("pub ", "").replace("_RASTER_SIDE", "_SIDE"));
const viewModel = await readFile("🧰️framework/🔨️modules/🛂️manifest/🖼️view-model/🦀️.rs", "utf8");
const paneCapacity = viewModel.match(/^pub const VIEW_CONTEXT_WINDOW_INSTANCES: usize = \d+;$/m)?.[0];
if (!paneCapacity) throw Error("View window capacity declaration changed");
const start = source.indexOf("fn physical_zoom(");
const end = source.indexOf("fn raster_needs_detail(", start);
if (constants?.length !== 2 || start < 0 || end < 0) throw Error("Rust density declarations changed");
const functions = source.slice(start, end).replaceAll("pub(super) ", "");
const float = value => Number.isInteger(value) ? String(value) + ".0" : String(value);
const floats = values => "[" + values.map(float).join(", ") + "]";
const option = value => value == null ? "None" : "Some(" + floats(value) + ")";
const cases = fixture.cases.map(row => {
  const [a, b, c, d, tx, ty] = row.transform;
  const [p, q, r, s, x, y] = row.tile ?? [1, 0, 0, 1, 0, 0];
  const world = [a*p + c*q, b*p + d*q, a*r + c*s, b*r + d*s, a*x + c*y + tx, b*x + d*y + ty];
  let density = "physical_zoom(" + float(row.zoom) + ", " + float(row.dpr ?? 0) + ")";
  if (row.panes) {
    const [left, top, w, h] = row.ownerRect ?? [0, 0, ...row.extent];
    const corners = [[left, top], [left + w, top], [left, top + h], [left + w, top + h]];
    const horizontal = corners.map(([x, y]) => a*x + c*y + tx);
    const vertical = corners.map(([x, y]) => b*x + d*y + ty);
    const bounds = row.unknownBounds ? null : [Math.min(...horizontal), Math.min(...vertical), Math.max(...horizontal), Math.max(...vertical)];
    const panes = row.panes.map(([x, y, w, h, z, dpr]) =>
      "RasterPane::measured(Some(" + floats([x, y]) + "), " + floats([w, h]) + ", " + float(z) + ", " + float(dpr) + ")");
    let inputs = panes.length ? "[" + panes.join(", ") + "].into_iter().flatten()" : "std::iter::empty::<RasterPane>()";
    if (row.repeatOffscreen) inputs = "std::iter::repeat_n(RasterPane::measured(Some([5000.0, 64.0]), [100.0, 100.0], 1.0, 3.0), " + row.repeatOffscreen + ").flatten().chain(" + inputs + ")";
    density = "pane_batches(" + inputs + ").flat_map(|batch| batch.into_iter().flatten()).filter_map(|pane| pane.projected_density(" + option(bounds) + ")).reduce(f64::max)";
  }
  const samplingArguments = ["[" + row.source.join(", ") + "]", "[" + row.samples.join(", ") + "]", option(row.crop), floats(row.extent), floats(world)];
  return "assert_eq!(if " + density + ".is_some_and(|zoom| image_needs_detail(zoom, " + samplingArguments.join(", ") + ")) { DETAIL_SIDE } else { BASE_SIDE }, " + row.expected + ", " + JSON.stringify(row.name) + ");";
});
await writeFile(outputPath, [...constants, paneCapacity].join("\n") + "\n" + functions + "\n#[test]\nfn neutral_fixture() {\n    " + cases.join("\n    ") + "\n}\n");
