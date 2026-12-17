f="C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/✍️edit-while-running/🦀️.rs"
s=open(f,encoding='utf-8').read()
s=s.replace('fn load(value: &str) -> Fem3dCommand {','fn load(direction: &str) -> Fem3dCommand {').replace('field: "value".into(), value: value.into() })\n}','field: "dof".into(), value: direction.into() })\n}')
s=s.replace('load("-30000")','load("Tx")').replace('load("-15000")','load("Ty")')
open(f,'w',encoding='utf-8').write(s)
