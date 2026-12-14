use std::mem::size_of;
fn main() {
 let s = size_of::<String>(); let os = size_of::<Option<String>>();
 let v = size_of::<Vec<u8>>(); let ov = size_of::<Option<Vec<u8>>>(); let u = size_of::<usize>();
 let static_min = s + 3*os + 2*v + ov + u;
 let simple_min = s + 5*os + 2*v + ov + u;
 let total = 16*static_min + 9*simple_min;
 assert_eq!((s,os,v,ov,u),(24,24,24,24,8));
 assert_eq!(total,4832); assert!(total>4096);
 println!("static={static_min} simple={simple_min} total={total} grant=4096");
}
