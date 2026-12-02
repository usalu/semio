import sys, re, subprocess
sys.path.insert(0, ".")
from carve_lib import *
S = "🧩️compositions/🗄️stdio"
SD = f"{HUB}/{S}"
head_router = subprocess.run(["git", "show", f"HEAD:🌎️hub/{S}/🔌️plugin/🦀️.rs"], capture_output=True, text=True, cwd=ROOT).stdout
fact = {m.group(2): (m.group(1), m.group(3)) for m in re.finditer(r"builder = builder\.(editor|viewer)::<([^>]+)>\(([^()]+)\(\)\);", head_router)}
import json
cfg = json.loads(read(f"{SD}/🧩️composition/🔣️.json"))
main = next(o for o in cfg["owners"] if o["main"])
def snake(n):
    return re.sub(r"([a-z0-9])([A-Z])", r"\1_\2", n).lower()
for lib in main["appLibraries"]:
    d = lib["root"].rsplit("/", 1)[0]
    variant = lib["variants"][0]
    role = "editor" if variant.endswith("Editor") else "viewer"
    wrap = "EditorApp" if role == "editor" else "ViewerApp"
    oldkey = [k for k in fact if k.endswith("::" + variant)]
    assert len(oldkey) == 1, variant
    typ = oldkey[0]
    r, factory = fact[typ]
    assert r == role
    write(f"{SD}/{lib['root']}", f'''//! 🏛️ Mounted app dispatch published from artifact-owned Stdio contributions.

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;

semio_framework_dispatch_macros::dyn_enum_close! {{
    /// 🎛️ Mounted app dispatch for this artifact dialect.
    pub enum {lib['enum']}: PluginApp {{
        {variant}(VcsArtifactApp<{wrap}<{typ}>>),
    }}
}}
''')
    libcrate = re.search(r'name = "([^"]+)"', read(f"{SD}/{d}/📦️packages/🦀️rust/Cargo.toml")).group(1).replace("-", "_")
    write(f"{SD}/{d}/🪪️registration/🦀️.rs", f'''//! 🪪️ The registration of the apps of `{lib['enum']}`: the plugin-independent half of their builder registration, compiled with the instance runtime of each app in its own unit, apart from the app's dispatch enum.

/// 🧳️ The {role} registration of `{variant}`, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn {snake(variant)}_registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {{
    semio_plugin::plugin_app_close_prelude::{role}_registration::<{typ}>({factory}())
}}

/// 🏭️ Builds the instances of `{variant}`.
pub struct {variant}Create;

impl semio_plugin::plugin_app_close_prelude::AppCreate for {variant}Create {{
    type App = {libcrate}::{lib['enum']};
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {{
        semio_plugin::plugin_app_close_prelude::{role}_instance::<{typ}, Self::App>(def, actor, mounted_policy, identity)
    }}
}}
''')
print("ok")
