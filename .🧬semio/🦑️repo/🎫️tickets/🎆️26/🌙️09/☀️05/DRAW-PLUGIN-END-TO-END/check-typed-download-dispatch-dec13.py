"""🧪 Exercise both exact typed signatures through the real enum and delegate macros."""
from pathlib import Path
import re
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = sys.argv[1] if len(sys.argv) > 1 else "wgpu-typed-download-dispatch-dec13.zip"
assert Path(name).name == name
source = generated / name
cache = Path(".cache/b/r/m/u/l/p43afb/debug/build/semio-framework-dispatch-macros")
macro, = cache.glob("*/out/libsemio_framework_dispatch_macros-*.dylib")
with ZipFile(source) as archive:
    app, = [name for name in archive.namelist() if name.endswith("/⚛️reactor/🔌️app/🦀️.rs")]
    media, = [name for name in archive.namelist() if name.endswith("/📜️declaration/🎞️media/🦀️.rs")]
    methods = re.findall(r"^    fn (?:take_typed_download_chunk|retire_typed_download)\([^\n]+\n[^\n]+\n    }", archive.read(app).decode(), re.M)
    assert len(methods) == 2
    declarations = archive.read(media).decode().split("/// 🪪 Exact acknowledged", 1)[1].split("/// ⬇️ Segmented", 1)[0].split("\n", 1)[1]
    declarations = declarations.replace(", semio_framework_value::RetireOwned", "")

def fixture(methods):
    return """
pub struct StepContext<'a>(pub &'a mut u8);
pub struct OriginalTurnFailure;
""" + declarations + """
mod producer {
    #[allow(unused_imports)]
    use semio_plugin_decl_media::{TypedDownloadRead, TypedDownloadRetirement, TypedDownloadToken};
    use semio_framework_dispatch_macros::dyn_enum;

    #[dyn_enum(delegate)]
    pub trait PluginApp: Send + 'static {
""" + "\n".join(methods) + """
    }
}
mod mounted {
    use producer::{PluginApp, PluginAppDelegate};
    use producer::__semio_dispatch_PluginApp;
    use semio_framework_dispatch_macros::dyn_enum_close;

    pub struct Native;
    impl PluginApp for Native {
        fn take_typed_download_chunk(&mut self, origin: semio_plugin_decl_media::TypedDownloadToken, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_plugin_decl_media::TypedDownloadRead, semio_framework_job::OriginalTurnFailure> {
            *cx.0 = origin.attempt;
            Ok(semio_plugin_decl_media::TypedDownloadRead::Chunk(vec![origin.sequence as u8]))
        }
        fn retire_typed_download(&mut self, origin: semio_plugin_decl_media::TypedDownloadToken, cx: &mut semio_framework_job::StepContext<'_>) -> Result<semio_plugin_decl_media::TypedDownloadRetirement, semio_framework_job::OriginalTurnFailure> {
            *cx.0 = origin.receiver as u8;
            Ok(semio_plugin_decl_media::TypedDownloadRetirement::Accepted)
        }
    }
    pub struct Original(Box<Native>);
    impl PluginAppDelegate for Original {
        type Target = Native;
        fn delegate_ref(&self) -> &Native { &self.0 }
        fn delegate_mut(&mut self) -> &mut Native { &mut self.0 }
    }
    dyn_enum_close! { pub enum DrawApps: PluginApp { Owner(Original) } }

    #[test]
    fn exact_calls_reach_the_original_native_owner() {
        let mut app = DrawApps::Owner(Original(Box::new(Native)));
        let origin = semio_plugin_decl_media::TypedDownloadToken { receiver: 91, operation: u64::MAX, generation: 4, sequence: 35, attempt: 9 };
        let mut visited = 0;
        assert!(matches!(app.take_typed_download_chunk(origin, &mut semio_framework_job::StepContext(&mut visited)),
            Ok(semio_plugin_decl_media::TypedDownloadRead::Chunk(bytes)) if bytes == [35]));
        assert_eq!(visited, 9);
        assert!(matches!(app.retire_typed_download(origin, &mut semio_framework_job::StepContext(&mut visited)),
            Ok(semio_plugin_decl_media::TypedDownloadRetirement::Accepted)));
        assert_eq!(visited, 91);
    }
}
"""

with TemporaryDirectory(prefix="dispatch-", dir=generated) as temp:
    temp = Path(temp)
    common = ["repo", "tools", "exec", "--light", "rustc", "--", "--edition=2024"]
    support, remainder = fixture(methods).split("mod producer {", 1)
    _, consumer = remainder.split("mod mounted {", 1)
    for crate, body in zip(("semio_framework_job", "semio_plugin_decl_media"), (support.split("/// 🧹", 1)[0].split("#[derive", 1)[0], support.split("pub struct OriginalTurnFailure;", 1)[1]), strict=True):
        support_source = temp / (crate + ".rs")
        support_rlib = temp / ("lib" + crate + ".rlib")
        support_source.write_text(body)
        subprocess.run(common + ["--crate-type=rlib", f"--crate-name={crate}", str(support_source), "-o", str(support_rlib)], check=True)
    dependencies = ["--extern", f"semio_framework_job={temp / 'libsemio_framework_job.rlib'}",
                    "--extern", f"semio_plugin_decl_media={temp / 'libsemio_plugin_decl_media.rlib'}",
                    "--extern", f"semio_framework_dispatch_macros={macro}", "-L", f"dependency={temp}", "-L", f"dependency={macro.parent}"]
    consumer_source = temp / "mounted.rs"
    consumer_source.write_text("mod mounted {" + consumer)
    producer_source = temp / "app.rs"
    producer_rlib = temp / "libproducer.rlib"
    executable = temp / "check"
    for qualified in (False, True):
        signatures = methods if qualified else [method.replace("semio_plugin_decl_media::", "") for method in methods]
        producer = fixture(signatures).split("mod producer {", 1)[1].split("mod mounted {", 1)[0].strip()
        assert producer.endswith("}")
        producer_source.write_text(producer[:-1])
        subprocess.run(common + dependencies + ["--crate-type=rlib", "--crate-name=producer", str(producer_source), "-o", str(producer_rlib)], check=True)
        args = common + dependencies + ["--extern", f"producer={producer_rlib}", "--test", str(consumer_source)]
        if qualified:
            subprocess.run(args + ["-o", str(executable)], check=True)
        else:
            rejection = subprocess.run(args + ["--emit=metadata", "-o", str(temp / "invalid.rmeta")], capture_output=True, text=True)
            assert rejection.returncode != 0 and "cannot find type `TypedDownloadToken`" in rejection.stderr, rejection.stderr
    subprocess.run([executable], check=True)
