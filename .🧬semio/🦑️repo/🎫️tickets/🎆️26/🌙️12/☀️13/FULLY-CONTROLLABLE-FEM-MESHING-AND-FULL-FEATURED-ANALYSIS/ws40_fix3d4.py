f="C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/✍️edit-while-running/🦀️.rs"
s=open(f,encoding='utf-8').read()
old='    edit(&mut app, &mut drivers, &mut seen, load("Ty"), 5).await;\n'
new='    edit(&mut app, &mut drivers, &mut seen, load("Ty"), 1).await;\n    for _ in 0..200 {\n        if !drivers.is_empty() { break; }\n        let _ = pump_results_host(&mut app, &mut drivers, 1, &mut 0, &mut seen).await;\n    }\n    let _ = pump_results_host(&mut app, &mut drivers, 3, &mut 0, &mut seen).await;\n'
assert s.count(old)==1
open(f,'w',encoding='utf-8').write(s.replace(old,new))
