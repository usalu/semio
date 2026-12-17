"""🧪 Typecheck exact staged helpers against real registry, media, job and retirement types."""
from pathlib import Path
from zipfile import ZipFile
import os,subprocess,sys
T=Path(__file__).resolve().parent
R=next(p for p in T.parents if (p/"AGENTS.md").exists())
G=T/"🗑️generated"/"typed-batch-native"
with ZipFile(T/"🗑️generated/wgpu-typed-download-batch-native-dec13.zip") as z:
 names=[n for n in z.namelist() if n.startswith("tree/") and n.endswith("/📥️staging/🧱️components/🦀️.rs")]
 assert len(names)==1
 s=z.read(names[0]).decode()
 a=s.index("    /// 📥 Reads one original typed chunk")
 b=s.index("    pub async fn take_media_export_chunk(",a)
 methods=s[a:b]
actual=(R/"🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🎞️media/🦀️.rs").read_text()
a=actual.index("/// ♻️ Complete segmented output fields")
b=actual.index("\n",actual.index('impl Drop for MediaDownloadRetirement',a))
retirement=actual[a:b]
harness="""extern crate self as semio_plugin_document_media;
use std::mem::size_of;
use semio_plugin_decl_media::ArtifactDownloadOutput;
use semio_plugin_ownership::bounded_ownership::ArtifactFixedRegistry;
pub mod media_export {
 use semio_framework_value::{RetirementDemand,ValueError};
 use semio_framework_value::retained_clone::RetainedCloneGrant;
 use semio_plugin_ownership::bounded_ownership::PluginLifecycleStep;
""" + retirement + """
}
pub struct MediaTransfers {
 pub segmented_downloads: ArtifactFixedRegistry<ArtifactDownloadOutput>,
 pub segmented_closures: ArtifactFixedRegistry<media_export::MediaDownloadRetirement>,
}
impl MediaTransfers {
""" + methods + """
}
"""
(G/"helpers.rs").write_text(harness)
prior=(G/"compile.rsp").read_text().splitlines()
args=[str(G/"helpers.rs"),"--crate-type=lib","--edition=2021","--crate-name","typed_download_helpers","-Zthreads=1","-Cdebuginfo=0","--emit=metadata","-o",str(G/"helpers.rmeta")]
args += [line for line in prior if line.startswith("-Ldependency=") or line.startswith("--extern=")]
args += ["--extern=semio_plugin_decl_media="+str(G/"libsemio_plugin_decl_media.rlib")]
rsp=G/"helpers.rsp";rsp.write_text("\n".join(args)+"\n")
r=subprocess.run(["repo","tools","exec","--light","rustup","--","run","nightly-2026-07-20","rustc","@"+str(rsp)],cwd=R,env=os.environ.copy(),text=True,stdout=subprocess.PIPE,stderr=subprocess.STDOUT)
print(r.stdout[-12000:])
print("exact helper compiler exit",r.returncode)
sys.exit(r.returncode)
