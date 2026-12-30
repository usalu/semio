import os,re,sys
T=os.path.dirname(os.path.abspath(__file__))
R=os.path.abspath(os.path.join(T,*[".."]*7))
S=R+"/🌎️hub/🧩️compositions/🗄️stdio"
TARGETS=[(S+"/🧩️extensions/📘️pdf/🦀️.rs",S+"/🧩️extensions/📘️pdf/📦️packages/🦀️rust/Cargo.toml","semio_hub_stdio_pdf","semio_hub_stdio_pdf::StdioPdfApps"),
         (S+"/🔌️plugin/🦀️.rs",S+"/📦️packages/🦀️rust/Cargo.toml","semio_hub_stdio_router","semio_hub_stdio_router::plugin::StdioApps")]
APP=re.compile(r"\s*builder = builder\.(editor|viewer|registered)::<([^>]+)>\(")
def generate(source,crate,apps):
    text=open(source,encoding="utf-8").read()
    body=re.search(r"pub fn plugin\(\)[^\n]*\{\n(.*?)\n\}\n",text,re.S).group(1).split("\n")
    header,checks=[],[]
    for line in body:
        line=line.replace(apps.split("::")[-1]+">",apps+">").replace("crate::",crate+"::")
        found=APP.match(line)
        if found:
            component=[h for h in header if ".component(" in h][-1:]
            checks.append((found.group(2).split("::")[-1],[h for h in header if ".component(" not in h]+component+[line]))
        elif re.match(r"\s*(let |builder = plan\.apply|builder = builder\.(host_artifact|component))",line):
            header.append(line)
    out=["#![recursion_limit = \"256\"]","use semio_plugin::PluginAssemblyError;","use semio_plugin::plugin_runtime::{install_plugin_bundle_result, PluginRuntime};",
         "fn caught(name: &str, run: impl FnOnce() -> Result<(), String>, failures: &mut Vec<String>) {",
         "    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)) {",
         "        Ok(Ok(())) => println!(\"assembled {name}\"),",
         "        Ok(Err(error)) => failures.push(format!(\"{name}: {error}\")),",
         "        Err(panic) => failures.push(format!(\"{name}: {}\", panic.downcast_ref::<String>().cloned().or_else(|| panic.downcast_ref::<&str>().map(|text| text.to_string())).unwrap_or_default())),",
         "    }","}"]
    for index,(name,lines) in enumerate(checks):
        out+=[f"fn app_{index}() -> Result<(), PluginAssemblyError> {{"]+lines+["    drop(builder);","    Ok(())","}"]
    out+=["#[test]","fn every_app_assembles() {","    let mut failures = Vec::new();"]
    out+=[f"    caught(\"{name}\", || app_{index}().map_err(|error| format!(\"{{error:?}}\")), &mut failures);" for index,(name,_) in enumerate(checks)]
    out+=["    caught(\"whole plugin\", || {",
          f"        let runtime = PluginRuntime::<{apps}>::new(semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT).map_err(|error| format!(\"{{error:?}}\"))?;",
          f"        install_plugin_bundle_result(&runtime, {crate}::plugin());",
          "        let bytes = semio_framework_async::poll::resolve_ready(semio_plugin::describe::describe_plugin(&runtime));",
          "        let descriptor: semio_framework::PackageDescriptor = semio_framework_value_intrinsic::FromValue::from_value(semio_os_kernel::pack_rt::decode_wire_value(&bytes).map_err(|error| format!(\"{error:?}\"))?).map_err(|error| format!(\"{error:?}\"))?;",
          "        let manifest = &descriptor.manifest;",
          "        if manifest.plugin_id == \"assembly-failed\" { return Err(format!(\"{:?}\", manifest.label)); }",
          "        let mut faults = Vec::new();",
          "        for app in manifest.apps.iter().filter(|app| !app.io.artifact.id.is_empty()) {",
          "            let declared = app.artifact_kinds.iter().chain(manifest.artifact_kinds.iter()).map(|kind| (kind.id.as_str(), kind.schema.as_str())).chain(manifest.hosted_artifact_kinds.iter().map(|kind| (kind.id.as_str(), kind.schema.as_str()))).find(|(id, _)| *id == app.io.artifact.id.as_str());",
          "            if declared.map(|(_, schema)| schema) != Some(app.io.artifact_schema.as_str()) { faults.push(format!(\"kind identity of {}\", app.id)); }",
          "        }",
          "        if let Err(fault) = manifest.validate_action_sets() { faults.push(fault.to_string()); }",
          "        println!(\"described {} apps\", manifest.apps.len());",
          "        if faults.is_empty() { Ok(()) } else { Err(faults.join(\"; \")) }",
          "    }, &mut failures);",
          f"    assert!(failures.is_empty(), \"{{}} of {len(checks)+1} checks failed:\\n{{}}\", failures.len(), failures.join(\"\\n\"));","}"]
    return "\n".join(out)+"\n",len(checks)
for source,manifest,crate,apps in [t for t in TARGETS if not [a for a in sys.argv[1:] if not a.startswith("--")] or t[2] in sys.argv[1:]]:
    code,count=generate(source,crate,apps)
    path=f"{T}/🗑️generated/{crate}-every-app.rs"
    open(path,"w",encoding="utf-8").write(code)
    text=open(manifest,encoding="utf-8").read()
    text=text.split("\n# 🔬️ temporary every-app check\n")[0]
    if "--revert" not in sys.argv:
        text+=f"\n# 🔬️ temporary every-app check\n[[test]]\nname = \"every_app_assembles\"\npath = \"{os.path.relpath(path,os.path.dirname(manifest))}\"\n"
    open(manifest,"w",encoding="utf-8").write(text)
    print(crate,count,"apps",re.search(r'^name = "([^"]+)"',text,re.M).group(1))
