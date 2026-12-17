f="C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/✍️edit-while-running/🦀️.rs"
s=open(f,encoding='utf-8').read()
s=s.replace('FemLoad::Area { .. } => Some((case, load, "pressure")), _ => None','FemLoad::MemberUdl { .. } => Some((case, load, "wz")), _ => None').replace('a nodal or area load in','a nodal or member load in')
open(f,'w',encoding='utf-8').write(s)
