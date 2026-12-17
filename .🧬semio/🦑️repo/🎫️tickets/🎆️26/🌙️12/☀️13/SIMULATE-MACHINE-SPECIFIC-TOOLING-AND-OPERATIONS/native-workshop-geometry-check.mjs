import assert from "node:assert/strict";
import {resolve,dirname} from "node:path";
const dir=import.meta.dir, out=dir+"/🗑️generated";
const lane=resolve(".cache/b/r/m/u/l/pf8a82");
const paths=[...new Bun.Glob("**/lib*.rlib").scanSync({cwd:lane,absolute:true})];
const libs=["native_registry","construction","kernel_contract","representation","vector","queries","validation","solid_boundaries"].map(n=>"semio_framework_3d_brep_"+n);
const extern=libs.flatMap(name=>{
  const names=paths.filter(path=>path.includes("/lib"+name+"-"));
  assert.equal(names.length,1,name+" "+names.join(","));
  return ["--extern",name+"="+names[0],"--extern",name+"="+names[0].replace(/\.rlib$/, ".rmeta")];
});
const locations=[...new Set(paths.map(dirname))].map(d=>"-Ldependency="+d);
const file=out+"/native-workshop-boundaries.rs", result=out+"/native-workshop-boundaries";
const points=await Bun.file("✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/💡️inferences/🧪️tests/🧫️cases/twist-drill.json").json();
const blind=points.tests.find(x=>x.id==="blindSeat");
const native=`
use semio_framework_3d_brep_construction::primitives::{make_planar_face_from_points,SolidPrimitive};
use semio_framework_3d_brep_kernel_contract::BrepOperation;
use semio_framework_3d_brep_native_registry::{BrepRegistry,build_pointed_bore};
use semio_framework_3d_brep_queries::{classification::point_in_solid,mass_properties::solid_volume};
use semio_framework_3d_brep_representation::topology::history::OpRecorder;
use semio_framework_3d_brep_solid_boundaries::pointed_bore::PointedBore;
use semio_framework_3d_brep_validation::validate_body;
use semio_framework_3d_brep_vector::Pnt3;

#[test]
fn pointed_pilot_has_a_closed_cone_and_intact_web(){
    let stock=SolidPrimitive::Box{origin:Pnt3::new(-0.02,-0.02,-0.015),width:0.04,depth:0.04,height:0.015};
    let radius=${points.tool.radius};
    let shoulder=${blind.expected.shoulderZ};let tip=${blind.expected.tipZ};
    let shape=PointedBore::new(stock,[0.0,0.0],radius,shoulder,tip).unwrap();
    let body=build_pointed_bore(shape);
    let bounds=validate_body(&body);
    assert!(bounds.iter().all(|finding| finding.code.starts_with("warning-")),"{bounds:?}");
    assert_eq!(body.solids.len(),1);
    let (id,_) = body.solids.iter().next().unwrap();
    let point=|x,z|format!("{:?}",point_in_solid(&body,id,Pnt3::new(x,0.0,z),1e-8).unwrap());
    assert_eq!(point(radius*0.25,(shoulder+tip)*0.5),"Outside");
    assert_eq!(point(radius*0.75,(shoulder+tip)*0.5),"Inside");
    assert_eq!(point(0.0,(tip-0.015)*0.5),"Inside");
    let volume=0.04*0.04*0.015-solid_volume(&body,id,1e-7).unwrap();
    assert!((volume-${blind.expected.removedVolume}).abs()<${blind.expected.removedVolume}*0.005,"{volume}");
}

#[test]
fn dado_concave_section_sweeps_a_closed_connected_board(){
    let mut kernel=BrepRegistry::new();
    let outline=[[0.0,0.0],[0.064,0.0],[0.064,0.008],[0.076,0.008],[0.076,0.0],[0.15,0.0],[0.15,0.025],[0.0,0.025]]
        .map(|[y,z]|Pnt3::new(0.0,y,z));
    let id=make_planar_face_from_points(&mut kernel.body,&outline,&mut OpRecorder::new()).unwrap();
    let face=kernel.register_face(id);
    let mut result=kernel.run_operation_sync(BrepOperation::Extrude{face,direction:[1.0,0.0,0.0],distance:0.4}).unwrap();
    assert_eq!(result.len(),1);
    let handle=result.pop().unwrap();
    let solid=kernel.solid_id(&handle).unwrap();
    let findings=validate_body(&kernel.body);
    assert!(findings.iter().all(|finding|finding.code.starts_with("warning-")),"{findings:?}");
    let volume=solid_volume(&kernel.body,solid,1e-8).unwrap();
    assert!((volume-(0.4*0.15*0.025-0.4*0.012*0.008)).abs()<1e-11,"{volume}");
    for x in [0.05,0.2,0.35] {
        let class=|y,z|format!("{:?}",point_in_solid(&kernel.body,solid,Pnt3::new(x,y,z),1e-8).unwrap());
        assert_eq!(class(0.07,0.004),"Outside");
        assert_eq!(class(0.07,0.012),"Inside");
        assert_eq!(class(0.082,0.004),"Inside");
    }
}
`;
const args=out+"/native-workshop-boundaries.args";
await Bun.write(file,native);
await Bun.write(args,["--edition=2024","--test",file,"-o",result,...locations,...extern].join("\n")+"\n");
const build=Bun.spawn(["repo","capacity","run","--memory=768","--","rustup","run","nightly-2026-07-20","rustc","@"+args],{stdout:"inherit",stderr:"inherit"});
assert.equal(await build.exited,0);
const run=Bun.spawn([result],{stdout:"inherit",stderr:"inherit"});
assert.equal(await run.exited,0);
