import sys
sys.path.insert(0, ".")
from carve_lib import *

G = "🧩️compositions/🌍️gis"
APPS = [
    dict(kind="gismap", emoji="🗺️", role="editor", crate="semio_s_artifact_gis_gismap", pkg="semio-s-artifact-gis-gismap", ty="editor::gis2d::Gis2dPlayApp", factory="editor::gis2d::create_gis2d_app", enum="GisMapEditorApp", trait="ArtifactEditor", label="GIS map editor", reg="editor_registration", inst="editor_instance"),
    dict(kind="gismap", emoji="🗺️", role="viewer", crate="semio_s_artifact_gis_gismap", pkg="semio-s-artifact-gis-gismap", ty="viewer::gismap::GisMapViewer", factory="viewer::gismap::create_gismap_viewer", enum="GisMapViewerApp", trait="ArtifactViewer", label="GIS map viewer", reg="viewer_registration", inst="viewer_instance"),
    dict(kind="gisterrain", emoji="🏔️", role="editor", crate="semio_s_artifact_gis_gisterrain", pkg="semio-s-artifact-gis-gisterrain", ty="editor::gis3d::Gis3dPlayApp", factory="editor::gis3d::create_gis3d_app", enum="GisTerrainEditorApp", trait="ArtifactEditor", label="GIS terrain editor", reg="editor_registration", inst="editor_instance"),
    dict(kind="gisterrain", emoji="🏔️", role="viewer", crate="semio_s_artifact_gis_gisterrain", pkg="semio-s-artifact-gis-gisterrain", ty="viewer::gisterrain::GisTerrainViewer", factory="viewer::gisterrain::create_gisterrain_viewer", enum="GisTerrainViewerApp", trait="ArtifactViewer", label="GIS terrain viewer", reg="viewer_registration", inst="viewer_instance"),
]
ROLE = {"editor": ("✏️", "EditorApp", "editor"), "viewer": ("👁️", "ViewerApp", "viewer")}

members, deps, lock_add, owners = [], [], {}, []
for a in APPS:
    re_, wrap, _ = ROLE[a["role"]]
    base = f"{G}/🗃️apps/{a['emoji']}{a['kind']}/{re_}{a['role']}"
    pk = f"{base}/📦️packages/🦀️rust"
    rbase = f"{base}/🪪️registration"
    rpk = f"{rbase}/📦️packages/🦀️rust"
    name = f"semio-hub-gis-{a['kind']}-{a['role']}"
    rname = name + "-registration"
    full = f"{a['crate']}::{a['ty']}"
    members += [pk, rpk]
    deps += [(name, pk), (rname, rpk)]
    create = f"{a['enum'][:-3]}Create"
    write(f"{HUB}/{base}/🦀️.rs", f'''//! {re_} The {a['label']} app of the `gis` plugin: the one instantiation of the instance runtime for [`{full}`], compiled here once so the plugin crate only delegates to it.

#![allow(async_fn_in_trait)]
#![recursion_limit = "256"]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::PluginApp;

semio_framework_dispatch_macros::dyn_enum_close! {{
    /// 🗃️ Closed runtime app of the {a['label']}.
    pub enum {a['enum']}: PluginApp {{
        App(VcsArtifactApp<{wrap}<{full}>, <{full} as semio_plugin::{a['trait']}>::Members>),
    }}
}}
''')
    write(f"{HUB}/{pk}/Cargo.toml", manifest(len(pk.split("/")), name, f"The {a['label']} app of the GIS plugin, instantiated once", 2, [a["pkg"], "semio-framework", "semio-framework-dispatch-macros", "semio-framework-job", "semio-framework-value", "semio-os-kernel", "semio-plugin"]))
    write(f"{HUB}/{rbase}/🦀️.rs", f'''//! 🪪️ The registration of the {a['label']} app of the `gis` plugin: the plugin-independent half of its builder registration, compiled with the app's instance runtime in its own unit, apart from the app's dispatch enum.

/// 🧳️ The {a['role']} registration of the {a['label']} app, added to the plugin through [`semio_plugin::PluginBuilder::registered`].
pub fn registration() -> semio_plugin::plugin_app_close_prelude::AppRegistration {{
    semio_plugin::plugin_app_close_prelude::{a['reg']}::<{full}>({a['crate']}::{a['factory']}())
}}

/// 🏭️ Builds the instances of the {a['label']} app.
pub struct {create};

impl semio_plugin::plugin_app_close_prelude::AppCreate for {create} {{
    type App = {name.replace("-", "_")}::{a['enum']};
    fn create(def: &semio_framework::AppDefinition, actor: semio_framework::kernel::ActorId, mounted_policy: semio_plugin::MountedOwnerPolicyV1, identity: &mut semio_os_kernel::os_vcs::io::binary::entity_identity::control::EntityIdentityAuthority<'_>) -> Result<Self::App, semio_framework::Fault> {{
        semio_plugin::plugin_app_close_prelude::{a['inst']}::<{full}, Self::App>(def, actor, mounted_policy, identity)
    }}
}}
''')
    write(f"{HUB}/{rpk}/Cargo.toml", manifest(len(rpk.split("/")), rname, f"The {a['label']} registration of the GIS plugin, compiled apart from its app", 2, [a["pkg"], name, "semio-framework", "semio-os-kernel", "semio-plugin"]))
    lock_add[name] = [a["pkg"], "semio-framework", "semio-framework-dispatch-macros", "semio-framework-job", "semio-framework-value", "semio-os-kernel", "semio-plugin"]
    lock_add[rname] = [a["pkg"], name, "semio-framework", "semio-os-kernel", "semio-plugin"]
    owners += [(name, f"🌎️hub/{pk}"), (rname, f"🌎️hub/{rpk}")]

hub_register(members, deps, f"{G}/🧩️component/📦️packages/🦀️rust", "semio-hub-norm-energy-din18599-viewer-registration = ")
lock_apply(HUB + "/Cargo.lock", add=lock_add, set_deps={"semio-hub-gis": lock_deps(HUB + "/Cargo.lock", "semio-hub-gis") + list(lock_add)})
owners_apply(add=owners)
print("ok", len(members))
