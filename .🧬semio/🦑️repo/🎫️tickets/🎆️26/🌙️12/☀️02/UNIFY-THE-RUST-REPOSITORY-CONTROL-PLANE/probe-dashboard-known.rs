//! 🔭 Probe the first noninteractive cached inventory publication.
use std::{path::Path,sync::Arc,time::Duration};
use semio_framework_repo_dashboard_inventory as inventory;
fn main(){
 let args=std::env::args().collect::<Vec<_>>();let root=Path::new(&args[1]);let catalog=root.join("catalog");let snapshot=inventory::cache_path(root);
 std::env::set_var("SEMIO_PLUGIN_CATALOG",&catalog);
 let initial=inventory::registry_at_with_catalog(root,&snapshot,Some(&catalog));
 assert!(initial.find("playground:shell").is_some());
 match args[2].as_str(){"missing"=>std::fs::remove_file(catalog.join("🚀️playgrounds.json")).unwrap(),"invalid"=>std::fs::write(catalog.join("🚀️playgrounds.json"),"{").unwrap(),"alternate"=>std::env::set_var("SEMIO_PLUGIN_CATALOG",root.join("other")),_=>panic!("mode")}
 let job=inventory::start_projected(root,false,|registry,_|Some(Arc::new(registry.entries().iter().map(|e|e.id.clone()).collect::<Vec<_>>())));
 match job.receiver.recv_timeout(Duration::from_secs(10)).unwrap(){inventory::Update::Ready(rows,phase)=>{println!("{phase}");for row in rows.iter(){println!("{row}");}},_=>panic!("expected projection")}
}
