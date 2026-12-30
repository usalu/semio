#[path = "../../../../../../../🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/table-keyboard.rs"] mod keyboard;
fn main() {
 let a:Vec<String>=std::env::args().skip(1).collect();
 let n=|i:usize|a[i].parse::<u32>().unwrap(); let b=|i:usize|a[i]=="1";
 let input=keyboard::TableKeyInput { key:&a[0], row:n(1), column:n(2), rows:n(3), columns:n(4), end:if a[14] == "none" { None } else { Some((n(14),n(15))) }, ctrl:b(5), meta:b(6), shift:b(7), alt:b(8), dirty:b(9), composing:b(10), caret:n(11) as usize, anchor:n(12) as usize, length:n(13) as usize };
 match keyboard::table_key_target(input) { Some((r,c))=>println!("{r},{c}"), None=>println!("none") }
}
