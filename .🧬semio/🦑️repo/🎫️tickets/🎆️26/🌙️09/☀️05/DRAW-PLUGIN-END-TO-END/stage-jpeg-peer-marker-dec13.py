from pathlib import Path
import hashlib,difflib,zipfile
root=Path.cwd();ticket=root/".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END";out=ticket/"🗑️generated/jpeg-peer-marker";out.mkdir(parents=True,exist_ok=True)
base=zipfile.ZipFile(ticket/"🗑️generated/wgpu-mounted-canvas-raster-exact-credit-dec13-jpeg-dependency-dependencies-peer.zip").read("peer/7688a9e9459de6e71cf3c921a8ff13c811e4e56de736e9fcd0002708ed2981b5").decode()
s=(ticket/"🗑️generated/jpeg-peer-receipts/decoder.rs").read_text().split("\n#[cfg(test)] mod allocation_tests")[0].rstrip("\n")+"\n"
assert hashlib.sha256(s.encode()).hexdigest()=="09cdb401f4cd4105e1147d2bc3b7c2ee4b6b488a5aff29be992f9a5b776f38e1"
before=s
def replace(a,b):
 global s
 assert s.count(a)==1,(a,s.count(a));s=s.replace(a,b)
replace('"markers"=>u64::try_from(self.input.data.len().saturating_sub(self.at).clamp(1,65537)).unwrap_or(65537)', '"markers"=>{let data=&self.input.data;let bound=if data.get(self.at)==Some(&255)&&data.get(self.at.saturating_add(1)).is_some_and(|m|matches!(*m,224..=239|254)){10}else{65537};u64::try_from(data.len().saturating_sub(self.at).clamp(1,bound)).unwrap_or(bound as u64)}')
replace('"markers"=>self.marker_step().map(|_|self.read_since(at))','"markers"=>self.marker_step().map(|inspected|inspected.unwrap_or_else(||self.read_since(at)))')
start=s.index(' fn marker_step(&mut self)->Result<(),JpegDecodeError>{');end=s.index(' fn frame(',start)
old=s[start:end]
new=old.replace('Result<(),JpegDecodeError>', 'Result<Option<u64>,JpegDecodeError>').replace('Ok(())','Ok(None)')
new=new.replace('  match marker {','  let mut inspected=None;\n  match marker {')
a='224..=239|254=>{if marker==224&&length>=16&&self.input.data[self.at..self.at+5]==*b"JFIF\\0"{self.jfif=true;}if marker==238&&length>=14&&self.input.data[self.at..self.at+5]==*b"Adobe"{self.adobe=self.input.data[self.at+11]as i8;}self.at=self.end;self.consumed=self.consumed.max(self.at);}'
b='224..=239|254=>{let mut examined=4;if marker==224&&length>=16{examined+=5;if self.input.data[self.at..self.at+5]==*b"JFIF\\0"{self.jfif=true;}}if marker==238&&length>=14{examined+=5;if self.input.data[self.at..self.at+5]==*b"Adobe"{examined+=1;self.adobe=self.input.data[self.at+11]as i8;}}self.at=self.end;self.consumed=self.consumed.max(self.at);inspected=Some(examined);}'
assert new.count(a)==1;new=new.replace(a,b);assert new.endswith('Ok(None)\n }\n');new=new[:-len('Ok(None)\n }\n')]+'Ok(inspected)\n }\n'
s=s[:start]+new+s[end:]
(ticket/"jpeg-peer-marker-on-receipts-dec13.guarded.patch").write_text("".join(difflib.unified_diff(before.splitlines(True),s.splitlines(True),fromfile="peer/jpeg-decoder.rs",tofile="peer/jpeg-decoder.rs")))
(ticket/"jpeg-peer-marker-dec13.guarded.patch").write_text("".join(difflib.unified_diff(base.splitlines(True),s.splitlines(True),fromfile="peer/jpeg-decoder.rs",tofile="peer/jpeg-decoder.rs")))
test=(ticket/"🗑️generated/jpeg-peer-receipts/decoder.rs").read_text().split("\n#[cfg(test)] mod allocation_tests",1)[1]
test=test.rsplit("\n}",1)[0]
test+="\n"+(ticket/"jpeg-peer-marker-test-dec13.rs").read_text().replace("ORACLE_JPEG",str(ticket/"🗑️generated/jpeg-flat-allocation/oracle.jpg")).replace("ORACLE_RGBA",str(ticket/"🗑️generated/jpeg-flat-allocation/oracle.rgba"))
(out/"decoder.rs").write_text(s+"\n#[cfg(test)] mod allocation_tests"+test+"\n}\n")
profile=(ticket/"🗑️generated/jpeg-paged/live-jpeg-profile.rs").read_text();prefix=profile[:profile.index("#[path = ")]
alloc=(ticket/"jpeg-peer-allocator-dec13.rs").read_text();(out/"root.rs").write_text(prefix+alloc+'\n#[path = "'+str(out/"decoder.rs")+'"] mod jpeg;\n')
args=(ticket/"🗑️generated/jpeg-paged/live-jpeg-profile.rustc").read_text().splitlines();args[args.index("--crate-name")+1]="jpeg_peer_marker";idx=next(i for i,v in enumerate(args) if v.endswith("/live-jpeg-profile.rs"));args[idx]=str(out/"root.rs");args[args.index("-o")+1]=str(out/"test");args+=["--test"];(out/"test.args").write_text("\n".join(args)+"\n")
print(hashlib.sha256(s.encode()).hexdigest())
