from pathlib import Path
import difflib,textwrap
p=Path(__file__).parent
base=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine")
k=base/"🎯️targets/🧊️wgpu/🏊️kernel-pool"
b=base/"🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/🦀️.rs"
root=k/"🦀️.rs"
manifest=k/"📦️packages/🦀️rust/Cargo.toml"
patch=""
def change(path,old,new):
 global patch
 patch+="".join(difflib.unified_diff(old.splitlines(True),new.splitlines(True),fromfile="a/"+str(path),tofile="b/"+str(path)))
s=b.read_text();start=s.index("    fn app_frame_fault_summary");end=s.index("    /// 🎠️ H3-wgpu-native",start)
part=s[start:end]
replacement="    pub(super) use semio_renderer_wgpu_kernel_pool::{app_frame_error_message, app_frame_program_fault};\n\n"
change(b,s,s[:start]+replacement+s[end:])
part=textwrap.dedent(part).replace("fn app_frame_program_fault(","pub fn app_frame_program_fault(").replace("pub(super) fn app_frame_error_message(","pub fn app_frame_error_message(")
newsource="//! 🧾 Formats native app-frame faults and their dispatch reports.\nuse protocol::pack_rt;\nuse semio_renderer_wgpu_contracts::ProgramFault;\n\n"+part
target=k/"🧾️frame-fault.rs"
patch+="".join(difflib.unified_diff([],newsource.splitlines(True),fromfile="/dev/null",tofile="b/"+str(target)))
s=root.read_text();a="extern crate semio_os_kernel as protocol;\n";assert s.count(a)==1
change(root,s,s.replace(a,a+"\n#[path = \"🧾️frame-fault.rs\"]\nmod frame_fault;\npub use frame_fault::{app_frame_error_message, app_frame_program_fault};\n"))
(p/"native-frame-fault-extraction.DRAFT.patch").write_text(patch)
print("ProgramBridge bytes removed:",len(s.encode()) if False else len(part.encode())-len(replacement.encode()))
