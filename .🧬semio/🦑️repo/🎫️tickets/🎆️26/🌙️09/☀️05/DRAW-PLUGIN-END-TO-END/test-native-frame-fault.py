from pathlib import Path
import subprocess,json,textwrap
p=Path(__file__).parent
lane=p/"🗑️generated/n1"
fp,=lane.rglob("lib-semio_os_kernel.json")
wanted={n:m for _,n,_,m in json.loads(fp.read_text())["deps"]}
v=next(x for x in lane.rglob("lib-semio_framework_value") if int.from_bytes(bytes.fromhex(x.read_text().strip()),"little")==wanted["semio_framework_value"])
wanted.update({n:m for _,n,_,m in json.loads(v.with_name(v.name+".json").read_text())["deps"] if n in ("serde_json","semio_framework_value_control_contract")})
libs={}
for n in ("semio_os_kernel","semio_framework","semio_framework_value","semio_framework_value_control_contract","serde_json"):
 files=list(lane.rglob("lib"+n+"-*.rlib"))
 if len(files)>1:files=[f for f in files if int.from_bytes(bytes.fromhex((f.parent.parent/"fingerprint"/("lib-"+n)).read_text().strip()),"little")==wanted[n]]
 assert len(files)==1,(n,files);libs[n]=files[0]
source=Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🧳️wasm-program-exchange/🦀️.rs").read_text();a=source.index("    fn app_frame_fault_summary");b=source.index("    /// 🎠️ H3-wgpu-native",a);old=textwrap.dedent(source[a:b]).replace("pub(super) fn app_frame_error_message", "pub fn app_frame_error_message")
diff=(p/"native-frame-fault-extraction.DRAFT.patch").read_text();rec=next(x for x in diff.split("--- ") if "🧾️frame-fault.rs" in x);part=rec.split("@@ ",1)[1].split("\n",1)[1];new="\n".join(x[1:] for x in part.splitlines() if x.startswith("+") and not x.startswith("+++"));new=new.replace("use semio_renderer_wgpu_contracts::ProgramFault;","use crate::ProgramFault;").replace("//! 🧾", "// 🧾")
header="extern crate semio_os_kernel as protocol;\n#[allow(dead_code)] struct ProgramFault { fault: Option<semio_framework::Fault>, text:String, frame:Option<()>, kernel:Option<()>, actor_call:Option<()>, create_app_source:Option<()> }\n"
tests="""#[test] fn same_fault_and_report() { for f in [&b""[..], &b"plain error"[..], &[255,0,98,97,100][..]] { for r in [&b""[..], &b"broken report"[..]] { assert_eq!(old::app_frame_error_message(f,r),new::app_frame_error_message(f,r)); } } assert_eq!(new::app_frame_error_message(b"plain error",b""),"plain error"); }"""
code=header+"mod old { use super::*; use protocol::pack_rt;\n"+old+"}\nmod new { use super::*;\n"+new+"}\n"+tests
rustc=subprocess.check_output(["rustup","which","--toolchain","nightly-2026-07-20","rustc"],text=True).strip();out=p/"🗑️generated/native-frame-fault-test";args=[rustc,"--edition=2021","--test","-","-o",str(out)]
for n,lib in libs.items():args.extend(["--extern",f"{n}={lib.with_suffix('.rmeta')}","--extern",f"{n}={lib}"])
for d in {x.parent for x in lane.rglob("*") if x.suffix in (".rlib",".rmeta",".dylib",".so",".dll")}:args.extend(["-L",f"dependency={d}"])
subprocess.run(args,input=code,text=True,check=True);subprocess.run([str(out.resolve())],check=True)
