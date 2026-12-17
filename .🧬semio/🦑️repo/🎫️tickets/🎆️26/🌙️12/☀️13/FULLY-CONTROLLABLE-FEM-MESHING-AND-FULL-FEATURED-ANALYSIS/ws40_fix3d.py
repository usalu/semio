f="C:/semio/✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/🧪️tests/✍️edit-while-running/🦀️.rs"
s=open(f,encoding='utf-8').read()
s=s.replace('fem3d_load_target("live", "l2")','fem3d_load_target("dead", "l1")')
old="    let _ = pump_results_host(&mut app, &mut drivers, 6, &mut 0, &mut seen).await;\n    let running"
new="    for _ in 0..200 {\n        let _ = pump_results_host(&mut app, &mut drivers, 1, &mut 0, &mut seen).await;\n        if !drivers.is_empty() { break; }\n    }\n    let _ = pump_results_host(&mut app, &mut drivers, 3, &mut 0, &mut seen).await;\n    let running"
assert s.count(old)==1
s=s.replace(old,new)
open(f,'w',encoding='utf-8').write(s)
