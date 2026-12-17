import re, shutil, sys
sys.dont_write_bytecode = True
g, root = sys.argv[1], "/home/deck/semio"
m3 = root + "/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any"
m = m3 + "/🧬️schema/🧬️mutations"
src = open(m + "/🦀️.rs").read()
src = src.replace('#[path = "../../🚪️io/', '#[path = "' + m3 + '/🚪️io/')
src = src.replace('#[path = "🧪️tests/', '#[path = "' + m + '/🧪️tests/')
tail = '\n#[path = "' + g + '/eng13-3d-ret/🦀️.rs"]\nmod retained;\npub use retained::Puzzle3dMutationPreparation;\n'
import os
os.makedirs(g + "/eng13-3d-pkg/🧬️schema/🧬️mutations", exist_ok=True)
src = src.replace("extern crate semio_os_kernel as vcs;", "extern crate semio_os_kernel as protocol;\nextern crate semio_os_kernel as vcs;", 1)
open(g + "/eng13-3d-pkg/🧬️schema/🧬️mutations/🦀️.rs", "w").write(src + tail)
for f in ["🟦️.ts", "🔗️.graphql", "🔣️.json", "🛰️.proto"]:
    shutil.copy(m + "/" + f, g + "/eng13-3d-pkg/🧬️schema/🧬️mutations/" + f)
t = open(g + "/eng13-3d-pkg/Cargo.toml").read().replace('path = "lib.rs"', 'path = "🧬️schema/🧬️mutations/🦀️.rs"')
open(g + "/eng13-3d-pkg/Cargo.toml", "w").write(t)
