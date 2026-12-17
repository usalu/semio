const [planner,cut]=process.argv.slice(2).map(path=>Bun.file(path));
const add=`/// 📏️ Resolves the rounding of independently derived coordinates on the same timber contact plane.
pub fn same_contact_plane(a: f64, b: f64) -> bool {
    let slop = (a.abs().max(b.abs()).max(1.0) * (8.0 * f64::EPSILON)).min(1e-10);
    a.is_finite() && b.is_finite() && (a-b).abs() <= slop
}
`;
const drafts=[];
function change(s,before,after){if(s.split(before).length!==2)throw Error(before);return s.replace(before,()=>after);}
const initial=await planner.text();
let plan=change(initial,"/// 🛠️ Plans an idealized nail and bounded tool envelopes using explicit witnesses.",add+"\n/// 🛠️ Plans an idealized nail and bounded tool envelopes using explicit witnesses.");
plan=change(plan,"!near(a[2],y[2])||!near(p[2],z[2])","!same_contact_plane(a[2],y[2])||!same_contact_plane(p[2],z[2])");
plan=change(plan," let tip=p[2]-n.length;"," let p=[p[0],p[1],z[2]];\n let tip=p[2]-n.length;");
plan=change(plan,"let backing_cavity=area*(a[2]-shaft_tip+n.tip_length/3.0);","let backing_cavity=area*(y[2]-shaft_tip+n.tip_length/3.0);");
drafts.push([planner,initial,plan]);
const original=await cut.text();
let lower=change(original,"    if board_bounds[0][2] != backing_bounds[1][2] || datum[2] != board_bounds[1][2] {\n        return Err(BrepError::InvalidInput(\"nail members must share their exact contact plane\".into()));",
"    use process3d_cut_plans::wood_nail_gun_contact::same_contact_plane;\n    if !same_contact_plane(board_bounds[0][2], backing_bounds[1][2]) || !same_contact_plane(datum[2], board_bounds[1][2]) {\n        return Err(BrepError::InvalidInput(\"nail members must share their contact plane\".into()));");
lower=change(lower,"&backing_local, [local_datum[0], local_datum[1], 0.0], nail.radius,","&backing_local, [local_datum[0], local_datum[1], backing_bounds[1][2] - origin[2]], nail.radius,");
drafts.push([cut,original,lower]);
const fmt=process.env.SEMIO_PLACEMENT_RUSTFMT;
for(const [f,before,after] of drafts){const r=Bun.spawnSync([fmt,"--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(after),stdout:"ignore",stderr:"pipe"});if(r.exitCode!==0)throw Error(r.stderr.toString());if(await f.text()!==before)throw Error("concurrent write "+f.name);}
for(const [f,before,after] of drafts){if(await f.text()!==before)throw Error("concurrent write "+f.name);await Bun.write(f,after);}
console.log("Shared Nail contact-plane proof and exact backing face entry written.");
