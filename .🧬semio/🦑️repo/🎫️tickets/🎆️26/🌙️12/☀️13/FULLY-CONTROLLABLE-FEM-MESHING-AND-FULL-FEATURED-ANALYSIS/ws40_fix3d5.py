f="C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/✍️edit-while-running/🦀️.rs"
s=open(f,encoding='utf-8').read()
s=s.replace('fn load(direction: &str)','fn load(value: &str)').replace('field: "dof".into(), value: direction.into()','field: "value".into(), value: value.into()')
s=s.replace('load("Ty")','load("-12345")').replace('load("Tx")','load("-54321")')
s=s.replace('assert!(dof.contains("Tx")','assert!(dof.contains("-54321")')
open(f,'w',encoding='utf-8').write(s)
