from pathlib import Path
import difflib
path=Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/⏲️tasks/🔗️extension-continuation/🦀️.rs")
a=path.read_text();anchor="    let registry = REGISTRY.with(|registry| registry.for_instance(instance));"
guard='''    if invocation.extension_id == "semio.framework" && invocation.capability == "clipboard-raster.grant" {
        return Err(semio_framework::Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new("clipboard.reserved-capability"), "clipboard raster authority belongs to the reserved operation"));
    }
'''
start=a.index("pub fn queue_extension_invocation(")
end=a.index("\n}",start)+2
body=a[start:end]
if body.count(anchor)!=1:raise SystemExit("extension issuer anchor changed")
b=a[:start]+body.replace(anchor,guard+anchor,1)+a[end:]
Path(__file__).with_name("clipboard-extension-issuer.DRAFT.patch").write_text("".join(difflib.unified_diff(a.splitlines(keepends=True),b.splitlines(keepends=True),fromfile="a/"+str(path),tofile="b/"+str(path))))
