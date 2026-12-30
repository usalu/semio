from pathlib import Path
import json,re,sqlite3,subprocess
root=Path(__file__).parent/'🗑️generated'
surface=Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧬️mutation-fixtures-surface/🦀️.rs')
editor=Path('🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🪟️surface/🖊️editor-app/🦀️.rs')
case=json.loads(surface.with_name("🧫️mounted-refresh.json").read_text())
db=sqlite3.connect(":memory:")
row=db.execute("select :instance,:otherInstance,:panel,:otherPanel,:copyBytes",case).fetchone()
assert db.execute("select ?<>? and ?<>? and ?>0",row).fetchone()==(1,)
def methods(path):
    s=path.read_text()
    result=[]
    for name in ['mounted_ui_refresh_pending','take_mounted_ui_refresh','mounted_ui_refresh_panel','take_mounted_ui_refresh_panel','mounted_job_preparation_retry_demand']:
        start=s.index('fn '+name+'(')
        result.append(s[start:s.index('\n',s.index('}',s.index('{',start)))])
    return '\n'.join(result).replace('&Self::Snapshot','&SurfaceSnapshot')
src=surface.read_text()
code="""
mod tool_contract { pub struct ArtifactInstanceOperationOwnerHandle; }
mod app_views { pub struct AppRenderOperationContext {pub app_instance_id:u32} }
mod semio_framework_value { #[derive(Default)] pub struct RetirementDemand {pub copy_bytes:usize,pub depth:usize} }
use tool_contract::*; use app_views::*;
struct SurfaceSnapshot { count:u32 }
struct E;struct App;
""" + src[src.index("thread_local!"):src.index('include!("🪟️editor')] + "impl E {"+methods(surface.parent/"🪟️editor-and-viewer-fixtures/🦀️.rs")+"} impl App {"+methods(editor)+"}"
code+="fn main(){let (instance,other,panel,other_panel,copy)=("+','.join(map(json.dumps,row))+");"
code+=src[src.index("    SURFACE_MOUNTED_REFRESH.with"):src.index("    let operation = crate::app_views")].replace('crate::tool_contract::ArtifactInstanceOperationOwnerHandle::new(App::build_instance_operation_owner())','ArtifactInstanceOperationOwnerHandle')
code+="let operation=AppRenderOperationContext{app_instance_id:instance};"+src[src.index('    let demand = App::mounted_job_preparation_retry_demand'):]
exe=root/'surface-forward'
subprocess.run(['rustc','--edition=2021','-o',str(exe),'-'],input=code,text=True,check=True)
subprocess.run([str(exe.resolve())],check=True)
print("Surface instance, panel, exact owner and retry demand passed")
