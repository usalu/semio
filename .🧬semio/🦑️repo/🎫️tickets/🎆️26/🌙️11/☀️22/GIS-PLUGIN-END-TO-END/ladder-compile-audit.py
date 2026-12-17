from pathlib import Path
import subprocess
import sys
root, compiler = map(Path, sys.argv[1:])
ticket = root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GIS-PLUGIN-END-TO-END"
generated = ticket / "🗑️generated/ladder-audit.rs"
output = ticket / "🗑️generated/ladder-audit.rmeta"
source = root / "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📏️decision/🧗️ladder/🦀️.rs"
stub = r'''extern crate self as serde_json;
#[derive(Clone,Debug)] pub struct Value;
impl Value {pub fn get(&self,_:&str)->Option<&Self>{None} pub fn as_u64(&self)->Option<u64>{None} pub fn as_array(&self)->Option<&Vec<Self>>{None}}
impl std::ops::Index<&str> for Value {type Output=Self;fn index(&self,_:&str)->&Self{self}}
#[macro_export] macro_rules! json {($($arg:tt)*)=>{$crate::Value}}
type Number=f64;
trait Field{fn number(&self,_:&str)->Number;fn optional(&self,_:&str)->Option<Number>;fn text(&self,_:&str)->&str;fn named(&self,_:&str)->Option<&str>;fn yes(&self,_:&str)->bool;fn has(&self,_:&str)->bool;}
impl Field for Value {fn number(&self,_:&str)->Number{0.} fn optional(&self,_:&str)->Option<Number>{None} fn text(&self,_:&str)->&str{""} fn named(&self,_:&str)->Option<&str>{None} fn yes(&self,_:&str)->bool{false} fn has(&self,_:&str)->bool{false}}
fn fraction(amount:Number,basis:Number)->Number{amount*basis/10000.}
fn reserved(_:&Value)->Number{0.}
'''
generated.parent.mkdir(parents=True,exist_ok=True)
generated.write_text(stub + '#[path=' + repr(str(source)).replace("'",'"') + '] mod ladder;\n')
try:
 subprocess.run([str(compiler),"--edition","2021","--crate-name","ladder_audit","--crate-type","lib","--emit","metadata",str(generated),"-o",str(output)],cwd=root,check=True)
finally:
 generated.unlink(missing_ok=True);output.unlink(missing_ok=True)
