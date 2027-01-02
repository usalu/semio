#[path = "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🎚️media-port-scope/🦀️.rs"]
mod scope;
fn main() {
 let input=std::env::args().nth(1).unwrap();
 match scope::parse_media_export_port(&input) {
  Err(_) => println!("invalid"),
  Ok((port, None)) => println!("plain:{}",port),
  Ok((port, Some((window,generation)))) => {
   assert_eq!(scope::qualify_media_export_port(port,window,generation).unwrap(),input);
   println!("qualified:{}:{}:{}",port,generation,window);
  }
 }
}
