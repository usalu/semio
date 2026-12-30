from pathlib import Path
import subprocess,sqlite3,json,hashlib
r=Path.cwd(); base=r/'🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🛬️ingress'
s=(base/'🦀️.rs').read_text();i=s.index('        if self.phase == Phase::Framed {');j=s.index('        if self.accepted == self.seal.bytes',i);block=s[i:j]
law=json.loads((base/'🧪️tests/🔁️reopen-law/finish-sequence.json').read_text());data=bytes.fromhex(law['frameHex']);assert sqlite3.connect(':memory:').execute('select hex(?)',(data,)).fetchone()[0]=='010161016200';assert hashlib.sha256(data).hexdigest()==law['sha256']
program=r'''
use std::mem::size_of;
#[derive(PartialEq)] enum Phase{Framed,Ready}
#[derive(Clone)]struct Sha256;impl Sha256{fn finalize(self)->[u8;32]{[3;32]}}
struct Seal{sha256:[u8;32]} struct Cursor{phase:Phase,sha256:Sha256,seal:Seal}
#[derive(Default)]struct Progress;struct Error;struct Effect;
fn pay(_: &mut Effect,_:usize,_:u64,_:usize)->Result<bool,Error>{Ok(true)}
fn receipt(_:usize)->Progress{Progress}fn invalid(_: &str)->Error{Error}
impl Cursor{fn advance(&mut self,finishing:bool,effect:&mut Effect)->Result<Progress,Error>{ BLOCK Ok(Default::default()) }}
fn main(){let mut c=Cursor{phase:Phase::Framed,sha256:Sha256,seal:Seal{sha256:[3;32]}};let mut e=Effect;assert!(c.advance(false,&mut e).is_ok());assert!(c.phase==Phase::Framed);assert!(c.advance(true,&mut e).is_ok());assert!(c.phase==Phase::Ready)}
'''.replace('BLOCK',block)
out=r/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/28/archive-finish';out.mkdir(parents=True,exist_ok=True)
rustc=Path.home()/'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc';subprocess.run([str(rustc),'--edition=2021','-Awarnings','-','-o',str(out/'check')],input=program,text=True,check=True,timeout=12);subprocess.run([str(out/'check')],check=True,timeout=5);print('actual framed branch preserves explicit finish; sqlite framing and hashlib digest agree')
