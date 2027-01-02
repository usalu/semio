import assert from "node:assert/strict";
import { readFile,mkdir,writeFile } from "node:fs/promises";
import { join } from "node:path";
const generated=join(import.meta.dirname,"🗑️generated"),parent=join(generated,"bim-ifc-column-mapped-body-stage"),sha=(b:Uint8Array|string)=>Bun.SHA256.hash(b,"hex");
const receipt=await readFile(join(parent,"review.json"));const parentPin="3e4ca14e6a7d6076ed79c6df44308de1370eeda52606e26ea49838f1888097eb";assert.equal(sha(receipt),parentPin);
const row=JSON.parse(receipt.toString()).changes.find((r:any)=>r.path.endsWith("📖️reader/🦀️.rs"));assert.ok(row);assert.equal(row.after,"c9153451faf1453449cdfc4cc8d911b96617b2b869da74f9173f856fda04a878");
const bytes=await readFile(join(parent,row.after));assert.equal(sha(bytes),row.after);let source=bytes.toString();
const change=(a:string,b:string)=>{assert.equal(source.split(a).length,2,"unique source anchor: "+a.slice(0,100));source=source.replace(a,b)};
change(`            return Rigid::from_axes(self.point(&args[0]), args.get(1).and_then(|axis| self.direction(axis)), args.get(2).and_then(|reference| self.direction(reference)));`,`            return args.first().map_or(Rigid::IDENTITY, |point| Rigid::from_axes(self.point(point), args.get(1).and_then(|axis| self.direction(axis)), args.get(2).and_then(|reference| self.direction(reference))));`);
change(`            return Rigid::from_axes(self.point(&args[0]), None, args.get(1).and_then(|reference| self.direction(reference)));`,`            return args.first().map_or(Rigid::IDENTITY, |point| Rigid::from_axes(self.point(point), None, args.get(1).and_then(|reference| self.direction(reference))));`);
change(`                let relative = self.axis_placement(&args[1]);
                if args[0].is_unset() {
                    relative
                } else {
                    relative.transformed_by(&self.world(&args[0]))
                }`,`                let (Some(parent), Some(placement)) = (args.first(), args.get(1)) else { return Rigid::IDENTITY };
                let relative = self.axis_placement(placement);
                if parent.is_unset() {
                    relative
                } else {
                    relative.transformed_by(&self.world(parent))
                }`);
change(`    fn plane_points(&self, value: &Part21Value) -> Vec<[f64; 2]> {
        value.as_list().map(|items| items.iter().map(|item| self.point(item)).map(|point| [point[0], point[1]]).collect()).unwrap_or_default()
    }`,`    fn plane_points(&self, value: &Part21Value) -> Option<Vec<[f64; 2]>> {
        value.as_list()?.iter().map(|item| self.mapped_point(item).map(|point| [point[0], point[1]])).collect()
    }`);
change(`            let points = self.plane_points(&args[0]);`,`            let points = self.plane_points(args.first()?)?;`);
change(`        let circle = self.follow_args(&args[0], "IFCCIRCLE")?;
        let centre = self.axis_placement(&circle[0]).origin;
        let trim = |at: usize| args[at].as_list().and_then(|items| items.first()).map(|item| self.point(item)).map(|point| [point[0], point[1]]);
        let (start, end) = (trim(1)?, trim(2)?);
        Some(Edge { start, end, bulge: bulge_of([centre[0], centre[1]], start, end, args[3].as_enum() == Some("T")) })`,`        let circle = self.follow_args(args.first()?, "IFCCIRCLE")?;
        let centre = self.checked_axis_placement(circle.first()?)?.origin;
        let trim = |at: usize| args.get(at)?.as_list()?.first().and_then(|item| self.mapped_point(item)).map(|point| [point[0], point[1]]);
        let (start, end) = (trim(1)?, trim(2)?);
        Some(Edge { start, end, bulge: bulge_of([centre[0], centre[1]], start, end, args.get(3)?.as_enum() == Some("T")) })`);
change(`            let mut points = self.plane_points(&args[0]);`,`            let mut points = self.plane_points(args.first()?)?;`);
change(`        let edges: Vec<Edge> = composite[0].as_list()?.iter().filter_map(|segment| self.follow_args(segment, "IFCCOMPOSITECURVESEGMENT")).filter_map(|segment| self.edge(&segment[2])).collect();`,`        let edges: Vec<Edge> = composite.first()?.as_list()?.iter().map(|segment| self.follow_args(segment, "IFCCOMPOSITECURVESEGMENT").and_then(|args| args.get(2)).and_then(|curve| self.edge(curve))).collect::<Option<_>>()?;`);
change(`            let centre = self.axis_placement(&args[2]).origin;`,`            let centre = self.checked_axis_placement(args.get(2)?)?.origin;`);
change(`            return Some(Section::Outline { outer: self.closed_loop(&args[2])?, holes: Vec::new() });`,`            return Some(Section::Outline { outer: self.closed_loop(args.get(2)?)?, holes: Vec::new() });`);
change(`        let holes = args[3].as_list()?.iter().filter_map(|curve| self.closed_loop(curve)).collect();
        Some(Section::Outline { outer: self.closed_loop(&args[2])?, holes })`,`        let holes = args.get(3)?.as_list()?.iter().map(|curve| self.closed_loop(curve)).collect::<Option<Vec<_>>>()?;
        Some(Section::Outline { outer: self.closed_loop(args.get(2)?)?, holes })`);
change(`        let representations = shape[2].as_list().unwrap_or_default();`,`        let representations = shape.get(2).and_then(Part21Value::as_list).unwrap_or_default();`);
change(`        self.representation_items(product, identifier).into_iter().find_map(|item| self.follow_args(item, "IFCPOLYLINE").map(|args| self.plane_points(&args[0]))).filter(|points| points.len() >= 2)`,`        self.representation_items(product, identifier).into_iter().find_map(|item| self.follow_args(item, "IFCPOLYLINE").and_then(|args| args.first()).and_then(|value| self.plane_points(value))).filter(|points| points.len() >= 2)`);
change(`        let section = self.section(&args[0])?;
        let profile = self.follow(&args[0])?;
        let profile_frame = ["IFCRECTANGLEPROFILEDEF", "IFCCIRCLEPROFILEDEF", "IFCISHAPEPROFILEDEF"]
            .into_iter().find_map(|kind| profile.entity(kind)).map_or(Rigid::IDENTITY, |fields| self.axis_placement(&fields[2]));
        Some(Extrusion { section, profile_frame, position: self.axis_placement(&args[1]), direction: self.direction(&args[2])?, depth: real(args, 3)? })`,`        let profile_value = args.first()?;
        let section = self.section(profile_value)?;
        let profile = self.follow(profile_value)?;
        let profile_frame = match ["IFCRECTANGLEPROFILEDEF", "IFCCIRCLEPROFILEDEF", "IFCISHAPEPROFILEDEF"]
            .into_iter().find_map(|kind| profile.entity(kind)) {
            Some(fields) => self.checked_axis_placement(fields.get(2)?)?,
            None => Rigid::IDENTITY,
        };
        Some(Extrusion { section, profile_frame, position: self.checked_axis_placement(args.get(1)?)?, direction: self.direction(args.get(2)?)?, depth: real(args, 3)? })`);
const anchor=`    fn mapped_point(&self, value: &Part21Value) -> Option<[f64; 3]> {
        let point = self.location(value.as_ref_id()?)?;
        point.iter().all(|value| value.is_finite()).then_some(point)
    }`;
change(anchor,anchor+`

    fn checked_axis_placement(&self, value: &Part21Value) -> Option<Rigid> {
        if value.is_unset() { return Some(Rigid::IDENTITY); }
        let (args, is_3d) = if let Some(args) = self.follow_args(value, "IFCAXIS2PLACEMENT3D") {
            (args, true)
        } else {
            (self.follow_args(value, "IFCAXIS2PLACEMENT2D")?, false)
        };
        if args.len() < if is_3d { 3 } else { 2 } { return None; }
        self.mapped_point(args.first()?)?;
        let axis = if is_3d { self.mapped_direction(args.get(1), [0.0, 0.0, 1.0])? } else { [0.0, 0.0, 1.0] };
        let reference_index = if is_3d { 2 } else { 1 };
        if let Some(reference) = args.get(reference_index).filter(|value| !value.is_unset()) {
            let reference = self.mapped_direction(Some(reference), [1.0, 0.0, 0.0])?;
            let dot = (0..3).map(|n| axis[n] * reference[n]).sum::<f64>();
            if !dot.is_finite() || 1.0 - dot.abs() <= 1e-12 { return None; }
        }
        Some(self.axis_placement(value))
    }`);
const out=join(generated,"bim-ifc-column-reader-guard-stage");await mkdir(out,{recursive:true});const after=sha(source);await writeFile(join(out,after),source);
const review=JSON.stringify({schema:"semio.bim.source-layer-review/v1",baseReviewSha256:parentPin,changes:[{path:row.path,before:row.after,after,source:"object",stage:"guest"}]},null,2)+"\n";
await writeFile(join(out,"review.json"),review);console.log(JSON.stringify({reviewSha256:sha(review),after}));
