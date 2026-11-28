"""Carves the norm extension hubs into one app crate per editor and viewer (the carve of `semio-hub-norm`). Idempotent only on a clean tree; run once."""
import os, re, bisect, json
R="/Users/ueli/Documents/semio"
EXT=R+"/🌎️hub/🧩️compositions/📕️norm/🧩️extensions"
hubs=[
 ("📒️energy","energy","semio-hub-norm-energy",[("din18599","Din18599","⚡️",True)]),
 ("📗️eurocode","eurocode","semio-hub-norm-eurocode",[("en1990","En1990","⚖️",False),("en1991","En1991","🏋️",False),("en1997","En1997","🌍️",False),("en1998","En1998","🫨️",False)]),
 ("📙️eurocode-materials","eurocode-materials","semio-hub-norm-eurocode-materials",[("en1995","En1995","🪵️",False),("en1996","En1996","🪨️",False),("en1999","En1999","🪶️",False)]),
]
art=os.listdir(R+"/✏️s/🔌️plugins/📕️norm/🗿️artifacts")
roles=[("editor","✏️","Editor","EditorApp","PlayApp","ArtifactEditor"),("viewer","👁️","Viewer","ViewerApp","","ArtifactViewer")]
workspace_deps=[];owners=[];lockblocks={};lockdeps={}
for dirn,ext,hubname,fams in hubs:
  hubdir=f"{EXT}/{dirn}"
  enum_lines="";from_lines=""; hubdeps=[]
  for f,C,e,members in fams:
    assert e+f in art,(e,f)
    for role,ri,Role,Wrap,suffix,Trait in roles:
      T=C+(suffix if role=="editor" else "Viewer")
      crate=f"{hubname}-{f}-{role}"
      d=f"{hubdir}/🗃️apps/{e}{f}/{ri}{role}"
      os.makedirs(d+"/📦️packages/🦀️rust",exist_ok=True)
      ty=f"semio_s_artifact_norm_{f}_{role}::{T}"
      mem=f", <{ty} as semio_plugin::{Trait}>::Members" if members else ""
      inst=f"VcsArtifactApp<{Wrap}<{ty}>{mem}>"
      open(d+"/🦀️.rs","w").write(f'''//! {ri} The {C} {role} app of the `{hubname.replace("semio-hub-","")}` plugin: the one instantiation of the instance runtime for [`{ty}`], compiled here once so the plugin crate only delegates to it.

#![allow(async_fn_in_trait)]

use semio_plugin::__semio_dispatch_PluginApp;
use semio_plugin::plugin_app_close_prelude::*;
use semio_plugin::PluginApp;

semio_framework_dispatch_macros::dyn_enum_close! {{
    /// 🗃️ Closed runtime app of the {C} {role}.
    pub enum {C}{Role}App: PluginApp {{
        App({inst}),
    }}
}}
''')
      open(d+"/📦️packages/🦀️rust/Cargo.toml","w").write(f'''[package]
workspace = "../../../../../../../../.."
name = "{crate}"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "The {C} {role} app of the {ext} Norm plugin, instantiated once"

[lints]
workspace = true

[package.metadata.semio]
role = "hub"

[lib]
path = "../../🦀️.rs"

[dependencies]
semio-s-artifact-norm-{f}-{role} = {{ workspace = true }}
semio-framework = {{ workspace = true }}
semio-framework-dispatch-macros = {{ workspace = true }}
semio-framework-job = {{ workspace = true }}
semio-framework-value = {{ workspace = true }}
semio-os-kernel = {{ workspace = true }}
semio-plugin = {{ workspace = true }}
''')
      rel=f"🧩️compositions/📕️norm/🧩️extensions/{dirn}/🗃️apps/{e}{f}/{ri}{role}/📦️packages/🦀️rust"
      workspace_deps.append((crate,rel))
      owners.append((crate,"🌎️hub/"+rel))
      enum_lines+=f"        {C}{Role}({crate.replace('-','_')}::{C}{Role}App),\n"
      from_lines+=f"    {C}{Role}({crate.replace('-','_')}::{C}{Role}App): {inst.replace('semio_plugin::','semio_plugin::')},\n"
      hubdeps.append(crate)
      lockblocks[crate]=f'''name = "{crate}"
version = "0.1.0"
dependencies = [
 "semio-framework",
 "semio-framework-dispatch-macros",
 "semio-framework-job",
 "semio-framework-value",
 "semio-os-kernel",
 "semio-plugin",
 "semio-s-artifact-norm-{f}-{role}",
]
'''
  p=hubdir+"/🦀️.rs"; s=open(p).read()
  enum_name=re.search(r"pub enum (\w+): PluginApp",s).group(1)
  doc=re.search(r"/// (🗃️[^\n]*)\n    pub enum",s).group(1)
  a=s.index("//#region 🗃️Apps"); b=s.index("//#endregion 🗃️Apps")
  new=f'''//#region 🗃️Apps
semio_framework_dispatch_macros::dyn_enum_close! {{
    /// {doc.rstrip('.')}; each app is instantiated once in its own crate.
    pub enum {enum_name}: PluginApp {{
{enum_lines}    }}
}}

/// 🪄️ Implements `From<instance>` for the fleet, so the builder takes each editor and viewer instance and routes it into the app crate that instantiates it.
macro_rules! apps_from_instance {{
    ($($variant:ident($wrapper:ty): $instance:ty),+ $(,)?) => {{
        $(
            impl From<$instance> for {enum_name} {{
                fn from(app: $instance) -> Self {{
                    Self::$variant(<$wrapper>::from(app))
                }}
            }}
        )+
    }};
}}

apps_from_instance! {{
{from_lines}}}
'''
  open(p,"w").write(s[:a]+new+s[b:])
  p=hubdir+"/📦️packages/🦀️rust/Cargo.toml"; s=open(p).read()
  s=s.replace("[dependencies]\n","[dependencies]\n"+"".join(f"{c} = {{ workspace = true }}\n" for c in hubdeps),1); open(p,"w").write(s)
  lockdeps[hubname]=hubdeps
# hub workspace Cargo.toml
p=R+"/🌎️hub/Cargo.toml"; s=open(p).read()
for dirn,*_ in hubs:
  anchor=f'    "🧩️compositions/📕️norm/🧩️extensions/{dirn}/📦️packages/🦀️rust",\n'; assert anchor in s
  mem="".join(f'    "{rel}",\n' for c,rel in workspace_deps if f"/{dirn}/" in rel)
  s=s.replace(anchor,anchor+mem,1)
a2='semio-hub-process-viewer-app = { path = "🧩️compositions/🏭️process/🗃️apps/👁️process-viewer/📦️packages/🦀️rust" }\n'
s=s.replace(a2,a2+"".join(f'{c} = {{ path = "{rel}" }}\n' for c,rel in workspace_deps),1); open(p,"w").write(s)
# owners
p=R+"/📋️build-owners.json"; s=open(p).read()
i=s.index('"name": "semio-hub-norm-eurocode-structural-en1994-viewer"'); j=s.index("    },\n",i)+len("    },\n")
rows="".join(f'''    {{
      "name": "{c}",
      "root": "{r}",
      "manifest": "{r}/Cargo.toml",
      "packages": []
    }},
''' for c,r in owners)
s=s[:j]+rows+s[j:]; open(p,"w").write(s); json.load(open(p))
# lock
p=R+"/🌎️hub/Cargo.lock"; s=open(p).read()
head,*blocks=s.split("[[package]]\n")
names=[re.match(r'name = "([^"]+)"',b).group(1) for b in blocks]
for c,body in sorted(lockblocks.items()):
  k=bisect.bisect_left(names,c); names.insert(k,c); blocks.insert(k,body+"\n")
out=head+"".join("[[package]]\n"+b for b in blocks)
for hubname,deps in lockdeps.items():
  m=re.search(r'name = "'+re.escape(hubname)+r'"\nversion = "0.1.0"\ndependencies = \[\n(.*?)\]\n',out,re.S)
  lst=sorted(set(re.findall(r'"([^"]+)"',m.group(1)))|set(deps))
  out=out[:m.start(1)]+"".join(f' "{x}",\n' for x in lst)+out[m.end(1):]
open(p,"w").write(out)
