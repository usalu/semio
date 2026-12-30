from pathlib import Path
import subprocess
import tempfile

job = next(Path("✏️s").glob("*plugins/*nest/*artifacts/*3d/*standards/*1/*subsets/*any/*editor/*modes/*edit/*tools/*nest"))
session = next(job.glob("*session/*.rs")).read_text()
start = session.index("fn same_problem(")
same_problem = session[start:session.index("\n}\n", start) + 2]
source = f"""
extern crate self as store;
use std::sync::Arc;
pub mod os_store {{ pub mod artifact_child {{
    use std::{{any::Any, marker::PhantomData, sync::Arc}};
    #[derive(Clone)]
    pub struct ArtifactChild<S> {{ pub child_id:String, pub local_owner:Option<Arc<dyn Any+Send+Sync>>, pub marker:PhantomData<S> }}
    impl<S> PartialEq for ArtifactChild<S> {{ fn eq(&self,other:&Self)->bool {{ self.child_id==other.child_id }} }}
}} }}
use os_store::artifact_child::ArtifactChild;
#[derive(Clone,PartialEq)] struct SemioMeshSnapshot;
#[derive(Clone,PartialEq)] enum Shape3d {{ Box, MeshChild {{ child:ArtifactChild<SemioMeshSnapshot> }} }}
#[derive(Clone,PartialEq)] enum ContainerShape3d {{ Box, MeshChild {{ child:ArtifactChild<SemioMeshSnapshot> }} }}
#[derive(Clone,PartialEq)] struct Part {{ shape: Shape3d }}
#[derive(Clone,PartialEq)] struct Container {{ shape: ContainerShape3d }}
#[derive(Clone)] struct Nest3dSnapshot {{ parts: Vec<Part>, containers:Vec<Container>, rules: u8 }}
{same_problem}
fn main() {{
 let child=ArtifactChild{{child_id:"shared-mesh".into(),local_owner:None,marker:std::marker::PhantomData}};
 let unresolved=Nest3dSnapshot{{parts:vec![Part{{shape:Shape3d::MeshChild{{child:child.clone()}}}}],containers:vec![Container{{shape:ContainerShape3d::MeshChild{{child:child.clone()}}}}],rules:0}};
 assert!(same_problem(&unresolved,&unresolved.clone()));
 let mut resolved_part=unresolved.clone();
 let Shape3d::MeshChild{{child}}=&mut resolved_part.parts[0].shape else {{unreachable!()}};
 child.local_owner=Some(Arc::new(SemioMeshSnapshot));
 assert!(resolved_part.parts==unresolved.parts);
 assert!(!same_problem(&unresolved,&resolved_part));
 assert!(same_problem(&resolved_part,&resolved_part.clone()));
 let mut replaced_target=resolved_part.clone();
 let ContainerShape3d::MeshChild{{child}}=&mut replaced_target.containers[0].shape else {{unreachable!()}};
 child.local_owner=Some(Arc::new(SemioMeshSnapshot));
 assert!(replaced_target.containers==resolved_part.containers);
 assert!(!same_problem(&resolved_part,&replaced_target));
 let mut replaced_target_again=replaced_target.clone();
 let ContainerShape3d::MeshChild{{child}}=&mut replaced_target_again.containers[0].shape else {{unreachable!()}};
 child.local_owner=Some(Arc::new(SemioMeshSnapshot));
 assert!(!same_problem(&replaced_target,&replaced_target_again));
}}
"""
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
rust = next(Path.home().glob(".rustup/toolchains/stable-*/bin/rustc"))
with tempfile.TemporaryDirectory(prefix="mesh-child-rebind-", dir=generated) as work:
    src = Path(work) / "check.rs"
    binary = Path(work) / "check"
    src.write_text(source)
    subprocess.run([str(rust), "--edition=2021", "-Awarnings", str(src), "-o", str(binary)], check=True)
    subprocess.run([str(binary)], check=True)
print("Actual 3D problem comparison detects attachment and replacement of part and container owners behind the same document identities.")
