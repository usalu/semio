//! 🚀️ Executes registry tools through their selected native admission and child custody.
use super::{array, text, trusted_registry, valid_build_options, tool_resolver, Host};
#[cfg(test)]
use super::{document, REGISTRY};
use crate::repo_cli::{capacity_observation, owned_child as process, run_record::Run, script_runtime::{namespace, path_with_runtime, prepare_workspace, native_registry, runtime_environment_supported, runtime_executable}, version};
use serde_json::Value;
use semio_framework_repo_library_build_unit_exec::tool_admission::{self as tool_policy,Arguments,Invocation,cargo::CargoChild,cargo_operands,admitted_here,canonical_environment,command_name,environment,owner,declared_request,variable_name};
#[cfg(test)]
use semio_framework_repo_library_build_unit_exec::tool_admission::wildcard;
#[cfg(test)]
use std::collections::BTreeMap;
use std::ffi::OsString;
use std::path::Path;
#[cfg(test)]
use std::path::PathBuf;
use std::process::Command;

#[path = "capture.rs"]
mod capture;

fn direct_bun_command(command:&str,args:&[String])->bool{
    tool_policy::direct_bun_command(command,args,crate::repo_cli::entrypoint::script_index)
}

#[derive(Clone,Copy,PartialEq,Eq)]
enum Preparation { Public, Light, GoTest }

struct Prepared {
    command:Command,
    cargo:Option<CargoChild>,
    launcher:Value,
    guarded:bool,
    capture:Option<capture::Prepared>,
    admission:Option<(capacity_observation::ToolAdmission,String)>,
}

fn prepare(parsed: &Arguments<'_>, args: &[String], root: &Path, env: version::Environment<'_>, mode:Preparation, completed:&mut Option<i32>)->Option<Prepared> {
    if env("SEMIO_KILL_LEDGER").is_some_and(|value| !value.is_empty()) { return None; }
    let registry = trusted_registry(root)?;
    let launcher = native_registry(root)?;
    if !runtime_environment_supported(&launcher["cache"]) { return None; }
    let protocol = version::language_protocol(root, &launcher).ok()?;
    let cache = &launcher["cache"];
    let runtime_name = env(text(&cache["runtimeEnvironment"])).filter(|value| !value.is_empty())
        .unwrap_or_else(|| launcher["implementation"]["entries"]["build"]["runtime"].as_str().unwrap_or_else(|| text(&launcher["selected"])).into());
    let runtime = &launcher["runtimes"][&runtime_name];
    let self_path = std::env::current_exe().ok()?.canonicalize().ok()?;
    #[cfg(windows)]
    let self_path = namespace::windows_spelling(&self_path)?;
    if parsed.capture && !capture::supports(root) { return None; }
    let known = owner(registry, parsed.tool, true).or_else(|| owner(registry, command_name(parsed.tool), false))?;
    let requested = if known["id"] == parsed.tool { text(&known["commands"][0]) } else { command_name(parsed.tool) };
    let platform = Host::current(None, env).platform;
    let go_test=mode==Preparation::GoTest&&known["id"]=="go"&&requested=="go"&&known["capacity"]["mode"]=="admit";
    let language = version::language(&protocol, array(&registry["languages"]), args, env, version::system_languages).ok()?;
    let mut cargo_tail=None;
    let admission=if go_test || admitted_here(registry, known, requested, parsed.tail, platform, parsed.light) {
        None
    } else {
        if mode!=Preparation::Public{return None;}
        let (operation,kind)=declared_request(registry,known,requested,parsed.tail,parsed.light)?;
        if operation=="cargo" {cargo_tail=cargo_operands(registry,known,requested,parsed.tail);}
        let notice=text(&registry["messages"]["admitting"][language]).replace("{tool}",text(&known["id"]));
        Some((capacity_observation::tool_admission(root,operation,kind,language,cargo_tail)?,notice))
    };
    let cwd = parsed.cwd.map_or_else(std::env::current_dir, std::path::absolute).ok()?;
    if !namespace::allowed_path(&cwd) || !cwd.is_dir() { return None; }
    let guarded = match (known["id"].as_str(), requested, parsed.tail.first().map(String::as_str)) {
        (Some("bun"), "bun", Some("test")) if mode==Preparation::Public => Some(semio_framework_repo_test_runner::guarded_bun::guarded_entry(root, &cwd, &parsed.tail[1..])?),
        (Some("bun"), _, _) if !direct_bun_command(requested, parsed.tail) => return None,
        _ => None,
    };
    let executable = if known["id"] == "bun" && known["id"] == runtime_name {
        Some(runtime_executable(root, &launcher, &runtime_name, args, env, completed)?)
    } else {
        let stores = version::runtime_stores(root, cache, &runtime_name, runtime, env).ok()?;
        crate::repo_cli::script_runtime::probe_runtime(&stores, root, &launcher, args, env, completed)?
    };
    let windows = cfg!(windows);
    let original = std::env::vars_os().map(|(key, value)| Some((key.into_string().ok()?, value))).collect::<Option<_>>()?;
    let mut ambient = canonical_environment(original, windows);
    let path = ambient.get("PATH").cloned();
    let launch = runtime["launch"]["environment"].as_object()?.iter()
        .map(|(name, value)| Some((name.clone(), value.as_str()?.into()))).collect::<Option<_>>()?;
    ambient.extend(canonical_environment(launch, windows));
    let launcher_directory = self_path.parent()?;
    let runtime_directory = executable.as_deref().and_then(Path::parent).unwrap_or(launcher_directory);
    ambient.insert("PATH".into(), path_with_runtime(runtime_directory, launcher_directory, path.as_deref()));
    ambient.insert("SEMIO_LANGUAGE".into(), language.into());
    let lookup = |key: &str| ambient.get(&variable_name(key, windows)).and_then(|v| v.to_str().map(str::to_owned));
    let resolver = tool_resolver(root, registry, Host::current(executable.as_deref(), &lookup));
    let resolution = resolver.command(known, Some(requested)).command?;
    let program = Path::new(&resolution.path);
    if !program.is_absolute() || (cfg!(windows) && !program.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("exe")))
        || (Some(program) == executable.as_deref() && known["id"] != runtime_name) {
        return None;
    }
    let mut command = Command::new(program);
    command.current_dir(cwd).env_clear().envs(environment(registry, known, ambient, root, windows));
    if let Some(guard) = &guarded {
        if !resolution.prefix.is_empty() || !resolution.suffix.is_empty() { return None; }
        command.arg(guard).arg(std::process::id().to_string()).env("SEMIO_WORKSPACE_ROOT", root);
    }
    command.args(&resolution.prefix);
    let cargo=if let Some(words)=cargo_tail{
        command.args(&parsed.tail[..parsed.tail.len()-words.len()]);
        Some(CargoChild::new(words,&resolution.suffix))
    }else{command.args(parsed.tail).args(&resolution.suffix);None};
    let receipt = parsed.capture.then(|| capture::Prepared::new(&command, &resolution.prefix, &resolution.suffix,
        known, &registry["messages"], language, parsed.expected.is_some()));
    Some(Prepared{command,cargo,launcher,guarded:guarded.is_some(),capture:receipt,admission})
}

fn refuse_usage(root:&Path,args:&[String],env:version::Environment<'_>,tool:Option<&str>)->Option<i32>{
    let launcher=native_registry(root)?;
    let protocol=version::language_protocol(root,&launcher).ok()?;
    let language=version::language(&protocol,array(&launcher["languages"]),args,env,version::system_languages).ok()?;
    let bytes=super::registry_bytes(root)?;
    let usage=semio_framework_tool_registry::exec_usage(&bytes,language)?;
    if let Some(tool)=tool{
        let live:Value=serde_json::from_slice(&bytes).ok()?;
        owner(&live,tool,true).or_else(||owner(&live,command_name(tool),false))?;
    }
    semio_framework_repo_profile::mark("tools.exec.native-usage",None);
    eprintln!("{usage}");
    Some(2)
}

/// 🧰️ Runs a supported registered tool with its authorized admission and owned child.
pub fn try_light_exec(args: &[String]) -> Option<i32> {
    let env = |name: &str| std::env::var(name).ok();
    let selected=tool_policy::arguments(args,&env,valid_build_options);
    if matches!(selected,Invocation::Unclaimed){return None;}
    let start = version::start_directory(&env).ok()?;
    let root = version::paired_root(&start).ok()??;
    let parsed=match selected{
        Invocation::Ready(parsed)=>parsed,
        Invocation::Invalid(tool)=>return refuse_usage(root,args,&env,tool),
        Invocation::Unclaimed=>return None,
    };
    let mut completed = None;
    let prepared = prepare(&parsed,args,root,&env,Preparation::Public,&mut completed);
    if completed.is_some() { return completed; }
    let Prepared{mut command,cargo,launcher,guarded,capture:receipt,admission}=prepared?;
    if let Err(code) = prepare_workspace(root, &launcher, args, &env, false)? { return Some(code); }
    let mut record=if admission.is_some()||receipt.is_some(){Run::start_build(root,args,&env)}else{Run::start(root,args,&env)};
    if let Some((_,notice))=&admission{
        eprintln!("{notice}");
        if let Some(record)=&mut record{record.copy(format!("{notice}\n").as_bytes());}
    }
    if let Some(receipt)=receipt{
        semio_framework_repo_profile::mark("tools.exec.native-capture",None);
        return Some(match admission{
            Some((admission,_))=>capture::run_admitted(receipt,command,parsed.expected,record,admission,cargo),
            None=>{
                let cancelled=crate::repo_cli::script_runtime::observe_cancellation()?;
                capture::run(receipt,command,parsed.expected,record,&cancelled)
            }
        });
    }
    if let Some(record)=&record{record.command_environment(&mut command);}
    if let Some((admission,_))=admission{return Some(process::run_admitted(command,record,|child|admission.run(child,cargo)));}
    if guarded { semio_framework_repo_profile::mark("tools.bun-test.guarded", None); }
    if !parsed.light { semio_framework_repo_profile::mark("tools.exec.capacity-free", None); }
    Some(process::run(command, record))
}

/// 🧭️ Prepares a registered read-only tool for a native owner that retains its bounded child.
pub(crate) fn prepare_light_probe(root:&Path,cwd:&Path,tool:&str,tail:&[String],args:&[String]) -> Option<Command> {
    let cwd=cwd.to_str()?;
    let parsed=Arguments{tool,cwd:Some(cwd),tail,light:true,capture:false,expected:None};
    let env=|name:&str|std::env::var(name).ok();
    let mut completed=None;
    let Prepared{command,..}=prepare(&parsed,args,root,&env,Preparation::Light,&mut completed)?;
    Some(command)
}

/// 📜️ Prepares a registered child under the native command's existing tool and setup policy.
pub(crate) fn prepare_inherited_tool(root:&Path,cwd:&Path,tool:&str,tail:&[String],args:&[String])->Result<Command,i32>{
    let parsed=Arguments{tool,cwd:Some(cwd.to_str().ok_or(75)?),tail,light:true,capture:false,expected:None};
    let env=|name:&str|std::env::var(name).ok();
    let mut completed=None;
    let Prepared{command,launcher,..}=prepare(&parsed,args,root,&env,Preparation::Light,&mut completed).ok_or_else(||completed.unwrap_or(75))?;
    prepare_workspace(root,&launcher,args,&env,false).ok_or(75)??;
    Ok(command)
}

/// 🐹️ Resolves Go under the verified parent test-file grant without taking another tool grant.
pub(crate) fn prepare_admitted_go_test(root:&Path,cwd:&Path,tail:&[String])->Option<Command>{
    if tail.len()!=2||tail[0]!="test" { return None; }
    let parsed=Arguments{tool:"go",cwd:Some(cwd.to_str()?),tail,light:true,capture:false,expected:None};
    let env=|name:&str|std::env::var(name).ok();
    let Prepared{command,..}=prepare(&parsed,&[],root,&env,Preparation::GoTest,&mut None)?;
    crate::repo_cli::capacity_observation::verify_test_file_parent(root)?;
    Some(command)
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
