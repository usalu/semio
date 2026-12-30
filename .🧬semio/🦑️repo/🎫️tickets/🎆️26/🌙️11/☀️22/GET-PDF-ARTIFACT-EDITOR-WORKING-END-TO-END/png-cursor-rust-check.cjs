const f=require("node:fs"),p=require("node:path"),a=require("node:assert/strict"),{inflateSync}=require("node:zlib"),{spawnSync}=require("node:child_process");
const root=__dirname, product=process.argv[2], gen=p.join(root,"🗑️generated"), literal=JSON.stringify;
const samples=[1,4096,4097,8201], artifacts=samples.map(count=>p.join(gen,"png-cursor-rust-"+count+".bin"));
const native=[
"#![allow(dead_code)]",
"#[path="+literal(p.resolve(product,"🗜️deflate/🦀️.rs"))+"] mod deflate;",
"fn check(count:usize,name:&str){let source:Vec<u8>=(0..count).map(|i|((i.wrapping_mul(91)^ (i/127))&255) as u8).collect();",
"let mut encoder=deflate::ZlibEncodeCursor::new();let mut out=Vec::new();",
"let blocks=source.chunks(deflate::ZLIB_ENCODE_BLOCK);let total=blocks.len();",
"for (index,block) in blocks.enumerate(){encoder.push(block,index+1==total,&mut out).unwrap();}",
"assert_eq!(deflate::zlib_decompress(&out).unwrap(),source);std::fs::write(name,out).unwrap();}",
"fn main(){",...samples.map((count,i)=>"check("+count+","+literal(p.resolve(artifacts[i]))+");"),"}",
].join("\n");
const src=p.join(gen,"png-cursor-rust-check.rs"),bin=src.replace(/\.rs$/,process.platform==="win32"?".exe":"-check");f.writeFileSync(src,native);
a.equal(spawnSync("rustup",["run","nightly-2026-07-20","rustc","--edition=2021",src,"-o",bin],{stdio:"inherit"}).status,0);
a.equal(spawnSync(bin,[],{stdio:"inherit"}).status,0);
samples.forEach((count,i)=>a.deepEqual(inflateSync(f.readFileSync(artifacts[i])),Buffer.from(Array.from({length:count},(_,at)=>(at*91^Math.floor(at/127))&255))));
console.log(samples.length,"actual Rust cursor outputs independently decoded, including exact and crossed 4096-byte boundaries");
