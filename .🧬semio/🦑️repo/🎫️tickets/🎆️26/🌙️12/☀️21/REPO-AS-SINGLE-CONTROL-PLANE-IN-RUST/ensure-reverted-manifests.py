import re
D="🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/"
rows={D+"📦️packages/🦀️rust/Cargo.toml":[f'console_{n} = {{ path = "../../🎛️console/{f}/📦️packages/🦀️rust", package = "semio-framework-repo-dashboard-console-{n}" }}' for n,f in(("kernel","🧠️kernel"),("terminal","⌨️terminal"),("web","🌐️web"))],
D+"🌀️daemon/📦️packages/🦀️rust/Cargo.toml":['semio-framework-repo-run-record = { path = "../../../../../../../🔨️modules/🏃️process/🏗️build/📜️run-record/📦️packages/🦀️rust" }'],
"🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/📦️packages/🦀️rust/Cargo.toml":['semio-framework-filesystem-workspace = { path = "../../../../../📁️filesystem/📝️workspace/📦️packages/🦀️rust" }'],
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚧️limits/⌨️command/📦️packages/🦀️rust/Cargo.toml":["semio-framework-schema-validator.workspace = true"],
"🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🦀️cargo/🛤️native/🛤️lanes/📦️packages/🦀️rust/Cargo.toml":["semio-framework-filesystem-workspace.workspace = true"]}
for p,lines in rows.items():
    s=open(p).read(); add=[l for l in lines if not re.search(r"(?m)^"+re.escape(l.split(" = ")[0].removesuffix(".workspace"))+r"(\.workspace)? *=",s)]
    if add:
        assert s.count("[dependencies]\n")==1
        open(p,"w").write(s.replace("[dependencies]\n","[dependencies]\n"+"".join(l+"\n" for l in add),1))
    print(p[-70:],"restored",len(add))
