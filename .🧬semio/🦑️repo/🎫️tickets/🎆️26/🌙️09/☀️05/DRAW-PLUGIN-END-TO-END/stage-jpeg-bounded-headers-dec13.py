from pathlib import Path
import zipfile,hashlib,difflib,json
root=Path.cwd();ticket=root/".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END";out=ticket/"🗑️generated/jpeg-bounded-headers";out.mkdir(parents=True,exist_ok=True)
archive=ticket/"🗑️generated/wgpu-mounted-canvas-raster-jpeg-admitted-dec13.zip"
with zipfile.ZipFile(archive) as z:
 name=next(n for n in z.namelist() if "📸️jpeg/📥️decode/" in n and n.endswith("/🦀️.rs"));base=z.read(name).decode()
assert hashlib.sha256(base.encode()).hexdigest()=="4c1e8211d3e63f9f3441292eb58eb1995e3c0cba93002a00f3a618d605ff8245"
old='let bound=if data.get(self.at)==Some(&255)&&data.get(self.at.saturating_add(1)).is_some_and(|m|matches!(*m,224..=239|254)){10}else{65537};u64::try_from(data.len().saturating_sub(self.at).clamp(1,bound)).unwrap_or(bound as u64)'
new='let bound=if data.get(self.at)==Some(&255)&&data.get(self.at.saturating_add(1)).is_some_and(|m|matches!(*m,224..=239|254)){10}else{19};u64::try_from(data.len().saturating_sub(self.at).clamp(1,bound)).unwrap_or(bound as u64)'
assert base.count(old)==1;s=base.replace(old,new)
old='"initialize"=>256,"transform"=>64';new='"initialize"=>{if self.initialize_at<self.component_count*2{let c=&self.components[self.initialize_at/2];if self.initialize_at%2==0{1}else{c.cols.saturating_mul(c.rows).saturating_mul(64).saturating_sub(c.samples.len()).clamp(1,64) as u64}}else{self.width.saturating_mul(self.height).saturating_mul(4).saturating_sub(self.image.pixels.len()).clamp(1,256) as u64}},"transform"=>64'
assert s.count(old)==1;s=s.replace(old,new)
(ticket/"jpeg-bounded-headers-dec13.guarded.patch").write_text("".join(difflib.unified_diff(base.splitlines(True),s.splitlines(True),fromfile=name.removeprefix("tree/"),tofile=name.removeprefix("tree/"))))
test=(ticket/"jpeg-bounded-headers-test-dec13.rs").read_text().replace("EFFECT_PATH",str(root/"🧰️framework/🔨️modules/🌱️value/♻️retirement/📦️owner/🧪️work/effect.rs")).replace("ORACLE_JPEG",str(ticket/"🗑️generated/jpeg-flat-allocation/oracle.jpg")).replace("ORACLE_RGBA",str(ticket/"🗑️generated/jpeg-flat-allocation/oracle.rgba"))
profile=(ticket/"🗑️generated/jpeg-paged/live-jpeg-profile.rs").read_text();prefix=profile[:profile.index("#[path = ")]
for label,body in [("old",base),("new",s)]:
 (out/(label+".rs")).write_text(body+"\n#[cfg(test)] mod quote_tests {use super::*;\n"+test+"\n}\n")
 (out/(label+"-root.rs")).write_text(prefix+'\n#[path = "'+str(out/(label+".rs"))+'"] mod jpeg;\n')
 args=(ticket/"🗑️generated/jpeg-paged/live-jpeg-profile.rustc").read_text().splitlines();args[args.index("--crate-name")+1]="jpeg_header_"+label;idx=next(i for i,v in enumerate(args) if v.endswith("/live-jpeg-profile.rs"));args[idx]=str(out/(label+"-root.rs"));args[args.index("-o")+1]=str(out/(label+"-test"));args+=["--test"]
 if label=="old":args+=["--cfg","old_quote"]
 (out/(label+".args")).write_text("\n".join(args)+"\n")
print(json.dumps({"base":hashlib.sha256(base.encode()).hexdigest(),"result":hashlib.sha256(s.encode()).hexdigest(),"patch":hashlib.sha256((ticket/"jpeg-bounded-headers-dec13.guarded.patch").read_bytes()).hexdigest()}))
