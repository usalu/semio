import assert from "node:assert/strict";
const root="✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d/🔨️modules/📐️slot-boundaries/",manifest=root+"📦️packages/🦀️rust/Cargo.toml",test=root+"🧪️dowel-pair/🦀️.rs",before=await Bun.file(manifest).text();assert(!await Bun.file(test).exists());let after=before+'\n[[test]]\nname = "dowel_pair"\npath = "../../🧪️dowel-pair/🦀️.rs"\n';Bun.TOML.parse(after);
const law=`//! 🧪️ Two independent socket boundaries preserve the original members on refusal.
use p3d_slot_boundaries::dowel_pair::exact_pair;
use semio_framework_3d_brep_engine::Brep;
#[test]
fn paired_x_sockets_keep_webs_and_publish_one_separate_dowel(){
 let mut k=Brep::new();let box_a=k.box_prim_sync(0.12,0.08,0.06).unwrap();let box_b=k.box_prim_sync(0.12,0.08,0.06).unwrap();let b=k.translate_sync(&box_b,[0.22,0.0,0.0]).unwrap();
 let a_entry=[0.12,0.04,0.03];let b_entry=[0.22,0.04,0.03];let offset=[-0.1,0.0,0.0];let before_a=k.precise_volume_sync(&box_a).unwrap();let before_b=k.precise_volume_sync(&b).unwrap();
 assert!(exact_pair(&mut k,&box_a,&b,a_entry,[0.219,0.04,0.03],offset,0.004,0.022,0.04,0.01).is_err());
 assert_eq!(k.precise_volume_sync(&box_a).unwrap(),before_a);assert_eq!(k.precise_volume_sync(&b).unwrap(),before_b);
 let narrow=k.box_prim_sync(0.12,0.01,0.06).unwrap();let narrow=k.translate_sync(&narrow,[0.22,0.038,0.0]).unwrap();let narrow_before=k.precise_volume_sync(&narrow).unwrap();
 assert!(exact_pair(&mut k,&box_a,&narrow,a_entry,b_entry,offset,0.004,0.022,0.04,0.01).is_err());
 assert_eq!(k.precise_volume_sync(&box_a).unwrap(),before_a);assert_eq!(k.precise_volume_sync(&narrow).unwrap(),narrow_before);
 assert!(exact_pair(&mut k,&box_a,&b,a_entry,b_entry,offset,0.004,0.019,0.04,0.01).is_err());
 let pair=exact_pair(&mut k,&box_a,&b,a_entry,b_entry,offset,0.004,0.022,0.04,0.01).unwrap();
 assert!(pair.sockets[0].matches(&pair.first));assert!(pair.sockets[1].matches(&pair.second));assert_eq!(pair.sockets[0].placement().1,[-1.0,0.0,0.0]);assert_eq!(pair.sockets[1].placement().1,[1.0,0.0,0.0]);
 for socket in &pair.sockets {let (depth,web)=socket.dimensions();assert!(depth>0.02&&web>=0.01);}
 let expected=std::f64::consts::PI*0.004_f64.powi(2)*0.022;assert!((before_a-k.precise_volume_sync(&pair.first).unwrap()-expected).abs()<expected*1e-5);assert!((before_b-k.precise_volume_sync(&pair.second).unwrap()-expected).abs()<expected*1e-5);
 for shape in [&pair.first,&pair.second,&pair.dowel] {k.validate_gate_sync(shape).unwrap()}
 assert!((k.precise_volume_sync(&pair.dowel).unwrap()-std::f64::consts::PI*0.004_f64.powi(2)*0.04).abs()<1e-11);
}
`;
const r=Bun.spawnSync(["/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt","--edition","2024","--config","skip_children=true","--emit","stdout"],{stdin:Buffer.from(law),stdout:"ignore",stderr:"pipe"});assert.equal(r.exitCode,0,r.stderr.toString());export const plannedEdits=[[manifest,before,after],[test,null,law]];console.log("Paired socket rollback, certificates, web and volume native law staged.");
