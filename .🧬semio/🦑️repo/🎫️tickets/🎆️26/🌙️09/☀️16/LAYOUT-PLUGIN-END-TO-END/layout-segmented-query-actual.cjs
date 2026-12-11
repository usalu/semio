const fs = require("node:fs");
const path = require("node:path");
const os = require("node:os");
const {spawnSync} = require("node:child_process");
const [unit, native, actorFrame, queryWire, fixture, boundary, checks] = process.argv.slice(2);
const exact = (input, a, end) => {
  const offset = input.indexOf(a);
  const close = input.indexOf(end, offset);
  if (offset < 0 || close < 0) throw Error(a);
  return input.slice(offset, close);
};
const extract = (file, a, b) => exact(fs.readFileSync(file, "utf8"),a,b);
const withoutDoc = file => fs.readFileSync(file, "utf8").replace(/^\/\/!.*\n/m, "");
const byteView = withoutDoc(path.join(unit,"📄️byte-view.rs"));
const provider = extract(path.join(unit,"📚️provider.rs"),"/// 📄️ Byte producers","/// 🔄️ A controlled transformation");
const wire = extract(queryWire,"const MAGIC:","#[cfg(test)]");
const header = extract(actorFrame,"#[derive(Clone,Copy,Debug,PartialEq,Eq)]","#[cfg(test)]");
const core = extract(path.join(unit,"🦀️.rs")," pub(super) fn encode_job_frame_step"," pub fn requires_execution");
const raw = extract(path.join(unit,"📥️input.rs")," pub fn encode_bytes_step"," pub fn unit(&self)");
const prepared = extract(native,"struct OriginalQueryFrame","impl VerifiedNativeArtifactCodec");
const cases = JSON.parse(fs.readFileSync(fixture, "utf8"));
const input = "const CASES: &[(&str,&str,&str,usize,usize,bool)] = &[" + cases.map(row=> "("+[row.name,row.doc,row.link].map(JSON.stringify).join(",")+","+[row.pack,row.spr,row.expected].join(",")+")").join(",") + "];";
const channel = fs.readFileSync("rust-toolchain.toml", "utf8").match(/^channel = "([^"]+)"/m)[1];
const toolchains = path.join(os.homedir(), ".rustup", "toolchains");
const rustcName = process.platform === "win32" ? "rustc.exe" : "rustc";
const installed = fs.readdirSync(toolchains).find(entry => entry.startsWith(channel) && fs.existsSync(path.join(toolchains, entry, "bin", rustcName)));
if (!installed) throw Error("missing pinned Rust compiler");
const target = path.join(path.dirname(fixture), "🗑️generated", "segmented-original");
fs.mkdirSync(target, {recursive:true});
try {
  const code = path.join(target,"case.rs");
  const bin = path.join(target,process.platform==="win32"?"case.exe":"case");
  fs.writeFileSync(code, [
    fs.readFileSync(boundary, "utf8"),
    "mod byte_view {\n" + byteView + "}",
    "use byte_view::GuestRelayBytes;",
    "mod byte_provider { use super::*;\n" + provider + "}",
    "mod actor_frame {use super::*;\n" + header + "}",
    "use actor_frame::OriginalJobSourceWireHeader;",
    "mod query_wire {\n" + wire + "}",
    "use query_wire::{OriginalQueryWire,HEADER_BYTES};",
    "mod borrowed {use super::*; impl GuestRelayUnitFlow{\n"+core+"}}",
    "impl GuestRelayInferenceInput {\n"+raw+"}",
    prepared, input,
    fs.readFileSync(checks, "utf8")
  ].join("\n"));
  const run = (binary, args) => {const result=spawnSync(binary,args,{stdio:"inherit"}); if(result.status!==0) throw Error("test failed "+result.status);};
  run(path.join(toolchains,installed,"bin",rustcName),["--edition=2024","-A","warnings",code,"-o",bin]);
  run(bin,[]);
} finally {fs.rmSync(target,{recursive:true,force:true});}
