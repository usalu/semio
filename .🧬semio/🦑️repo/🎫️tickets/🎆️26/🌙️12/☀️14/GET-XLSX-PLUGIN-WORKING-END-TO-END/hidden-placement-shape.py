from pathlib import Path
import subprocess

root = Path.cwd()
ticket = Path(__file__).parent
subsets = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets'
methods = []
for profile in ['🧱️base', '🔒️strict', '🌉️transitional']:
    source = (subsets / profile / '✏️editor/🦀️.rs').read_text()
    start = source.index('    fn paste_placement(')
    end = source.index('    fn paste_operations(', start)
    methods.append(source[start:end])

preamble = r'''
extern crate self as semio_plugin;
extern crate self as semio_s_artifact_stdio_xlsx_base;
pub mod kernel { #[derive(Clone,Debug,PartialEq)] pub struct PastePlacement; #[derive(Debug)] pub struct ClipboardError; }
pub mod app { pub struct InteractionView<'a>(pub &'a ()); }
pub struct ArtifactView<'a,T>{pub snapshot:&'a T} pub struct ConfigView<'a,T>{pub snapshot:&'a T}
pub struct Snapshot; pub struct Config; pub struct Pin;
pub mod worksheet_pin { pub mod config { pub fn current<'a>(_: &'a crate::ConfigView<'_,crate::Config>)->Option<&'a crate::Pin>{None} } }
pub mod clipboard {
 pub fn placement_active(_: &crate::Snapshot,_: Option<&crate::Pin>,_: &crate::app::InteractionView<'_>,p:crate::kernel::PastePlacement)->Result<crate::kernel::PastePlacement,crate::kernel::ClipboardError>{Ok(p)}
}
pub mod editor { pub mod xlsx { pub mod standards { pub mod v_ecma_376 { pub mod subsets { pub mod base { pub use crate::clipboard; } } } } } }
trait Editor { type Snapshot; type Config;
 fn paste_placement(doc:&ArtifactView<'_,Self::Snapshot>,cfg:&ConfigView<'_,Self::Config>,interaction:&app::InteractionView<'_>,placement:kernel::PastePlacement)->Result<kernel::PastePlacement,kernel::ClipboardError>;
}
'''
source = preamble + '\n'.join('struct P%d; impl Editor for P%d { type Snapshot=Snapshot; type Config=Config;\n%s\n}' % (i, i, method) for i, method in enumerate(methods)) + '\nfn main() {}\n'
out = ticket / '🗑️generated/hidden-placement-shape'
result = subprocess.run(['rustc', '--edition=2021', '-', '-o', str(out)], input=source, text=True, capture_output=True)
if result.returncode:
    print(result.stderr)
    raise SystemExit(result.returncode)
print('compiled actual Base, Strict and Transitional paste-placement implementations against the shared fallible contract and import shape')
