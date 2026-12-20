//! 🚀️ Executes registry tools through their selected native admission and child custody.
use super::{array, text, observe_registry, valid_build_options, tool_resolver, Host, REGISTRY_PATH};
use semio_framework_tool_registry::ExecutionObservation;
#[cfg(test)]
use super::{document, REGISTRY};
use crate::repo_cli::{capacity_observation, owned_child as process, run_record::Run, script_runtime::{namespace, path_with_runtime, prepare_workspace, runtime_executable}, version::{self, native_registry, runtime_environment_supported}};
use serde_json::Value;
use semio_framework_repo_library_build_unit_exec::tool_admission::{self as tool_policy,Arguments,Invocation,cargo::CargoChild,cargo_operands,admitted_here,canonical_environment,command_name,environment,owner,declared_request,variable_name};
#[cfg(test)]
use semio_framework_repo_library_build_unit_exec::tool_admission::wildcard;
#[cfg(test)]
use std::collections::BTreeMap;
#[cfg(test)]
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

fn deny<T>(reason:&'static str,path:impl AsRef<std::ffi::OsStr>,value:impl ToString)->Option<T>{capacity_observation::refuse(reason,path,value)}

thread_local!{static STEP:std::cell::Cell<&'static str>=const{std::cell::Cell::new("start")};}

/// 📍 Names the stage of [`prepare`] that runs next, so a refusal that recorded nothing still says where the preparation ended.
fn at(step:&'static str){STEP.set(step);}

#[path = "capture.rs"]
mod capture;
#[path = "missing.rs"]
mod missing;

fn direct_bun_command(command:&str,args:&[String])->bool{
    tool_policy::direct_bun_command(command,args,crate::repo_cli::entrypoint::script_index)
}

#[derive(Clone,Copy,PartialEq,Eq)]
enum Preparation { Public, Light, GoTest, Owner }

struct Prepared {
    command:Command,
    cargo:Option<CargoChild>,
    launcher:Value,
    guarded:bool,
    workspace:bool,
    capture:Option<capture::Prepared>,
    admission:Option<(capacity_observation::ToolAdmission,String)>,
}

fn prepare(parsed: &Arguments<'_>, args: &[String], root: &Path, env: version::Environment<'_>, mode:Preparation, completed:&mut Option<i32>)->Option<Prepared> {
    at("registry");
    if env("SEMIO_KILL_LEDGER").is_some_and(|value| !value.is_empty()) { return deny("killLedger", root, "SEMIO_KILL_LEDGER"); }
    let query = (mode == Preparation::Public && parsed.light && !parsed.capture).then_some((parsed.tool, parsed.tail));
    let registry = match observe_registry(root, query) {
        ExecutionObservation::Trusted(registry) => registry,
        ExecutionObservation::Changed => {
            let _: Option<()> = capacity_observation::deny_stale_binary_contract("registryChanged", root.join(REGISTRY_PATH), parsed.tool);
            if let Some(code) = semio_framework_repo_cli_build_request::reinstall::heal(args) { *completed = Some(code); }
            return None;
        }
        ExecutionObservation::Unavailable => return deny("toolRegistry", root.join(REGISTRY_PATH), parsed.tool),
    };
    let launcher = native_registry(root).or_else(|| deny("launcherRegistry", root.join(version::REGISTRY_PATH), parsed.tool))?;
    if !runtime_environment_supported(&launcher["cache"]) { return deny("runtimeEnvironment", root.join(version::REGISTRY_PATH), "cache environment variables"); }
    let protocol = version::language_protocol(root, &launcher).ok().or_else(|| deny("languageProtocol", root.join(version::REGISTRY_PATH), "language protocol"))?;
    at("runtime-selection");
    let cache = &launcher["cache"];
    let runtime_name = env(text(&cache["runtimeEnvironment"])).filter(|value| !value.is_empty())
        .unwrap_or_else(|| launcher["implementation"]["entries"]["build"]["runtime"].as_str().unwrap_or_else(|| text(&launcher["selected"])).into());
    let runtime = &launcher["runtimes"][&runtime_name];
    let self_path = std::env::current_exe().ok().and_then(|path| path.canonicalize().ok()).or_else(|| deny("selfPath", "current executable", "canonical path"))?;
    #[cfg(windows)]
    let self_path = namespace::windows_spelling(&self_path).or_else(|| deny("selfPath", "current executable", "canonical path"))?;
    at("tool-selection");
    if parsed.capture && !capture::supports(root) { return deny("captureUnsupported", root, parsed.tool); }
    let known = owner(registry, parsed.tool, true).or_else(|| owner(registry, command_name(parsed.tool), false)).or_else(|| deny("toolUnknown", root.join(REGISTRY_PATH), parsed.tool))?;
    let requested = if known["id"] == parsed.tool { text(&known["commands"][0]) } else { command_name(parsed.tool) };
    let sealed:Vec<String>;
    let rebuilt;
    let parsed=match cargo_operands(registry,known,requested,parsed.tail){
        Some(words)=>{
            sealed=[&parsed.tail[..parsed.tail.len()-words.len()],&semio_framework_repo_cargo_request::locked_arguments::locked(words)[..]].concat();
            rebuilt=Arguments{tool:parsed.tool,cwd:parsed.cwd,tail:&sealed,light:parsed.light,capture:parsed.capture,expected:parsed.expected};
            &rebuilt
        }
        None=>parsed,
    };
    let platform = Host::current(None, env).platform;
    let go_test=mode==Preparation::GoTest&&known["id"]=="go"&&requested=="go"&&known["capacity"]["mode"]=="admit";
    let owner=mode==Preparation::Owner&&known["id"]=="cargo"&&requested=="cargo";
    let language = version::language(&protocol, array(&registry["languages"]), args, env, version::system_languages).ok().or_else(|| deny("languageUnknown", root, "SEMIO_LANGUAGE"))?;
    at("admission");
    let mut cargo_tail=None;
    let admission=if go_test || owner || admitted_here(registry, known, requested, parsed.tail, platform, parsed.light) {
        None
    } else {
        if mode!=Preparation::Public{return deny("probeNotAdmitted", root, parsed.tool);}
        let (operation,kind)=declared_request(registry,known,requested,parsed.tail,parsed.light).or_else(||deny("requestUndeclared", root.join(REGISTRY_PATH), format!("{} {}", parsed.tool, parsed.tail.join(" "))))?;
        if operation=="cargo" {cargo_tail=cargo_operands(registry,known,requested,parsed.tail);}
        let notice=text(&registry["messages"]["admitting"][language]).replace("{tool}",text(&known["id"]));
        Some((capacity_observation::tool_admission(root,operation,kind,language,cargo_tail,parsed.light)?,notice))
    };
    at("working-directory");
    let cwd = parsed.cwd.map_or_else(std::env::current_dir, std::path::absolute).ok().or_else(|| deny("workingDirectoryUnreadable", parsed.cwd.unwrap_or("."), root.display()))?;
    if !namespace::allowed_path(&cwd) { return deny("workingDirectoryForbidden", &cwd, root.display()); }
    if !cwd.is_dir() { return deny("workingDirectoryMissing", &cwd, root.display()); }
    at("runtime-executable");
    let guarded = match (known["id"].as_str(), requested, parsed.tail.first().map(String::as_str)) {
        (Some("bun"), "bun", Some("test")) if mode==Preparation::Public => Some(semio_framework_repo_test_runner::guarded_bun::guarded_entry(root, &cwd, &parsed.tail[1..]).or_else(|| deny("bunGuard", &cwd, parsed.tail.join(" ")))?),
        (Some("bun"), _, _) if !direct_bun_command(requested, parsed.tail) => return deny("bunIndirect", &cwd, requested),
        _ => None,
    };
    let executable = if known["id"] == "bun" && known["id"] == runtime_name {
        Some(runtime_executable(root, &launcher, &runtime_name, args, env, completed).or_else(|| deny("runtimeUnavailable", root, &runtime_name))?)
    } else {
        let stores = version::runtime_stores(root, cache, &runtime_name, runtime, env).ok().or_else(|| deny("runtimeUnavailable", root, &runtime_name))?;
        crate::repo_cli::script_runtime::probe_runtime(&stores, root, &launcher, args, env, completed).or_else(|| deny("runtimeUnavailable", root, &runtime_name))?
    };
    at("environment");
    let windows = cfg!(windows);
    let original = std::env::vars_os().map(|(key, value)| Some((key.into_string().ok()?, value))).collect::<Option<_>>().or_else(|| deny("environmentNotUnicode", root, "process environment"))?;
    let mut ambient = canonical_environment(original, windows);
    let path = ambient.get("PATH").cloned();
    let launch = runtime["launch"]["environment"].as_object().or_else(|| deny("launchEnvironment", root.join(version::REGISTRY_PATH), &runtime_name))?.iter()
        .map(|(name, value)| Some((name.clone(), value.as_str()?.into()))).collect::<Option<_>>().or_else(|| deny("launchEnvironment", root.join(version::REGISTRY_PATH), &runtime_name))?;
    ambient.extend(canonical_environment(launch, windows));
    let launcher_directory = self_path.parent().or_else(|| deny("selfPath", "current executable", "canonical path"))?;
    let runtime_directory = executable.as_deref().and_then(Path::parent).unwrap_or(launcher_directory);
    ambient.insert("PATH".into(), path_with_runtime(runtime_directory, launcher_directory, path.as_deref()));
    ambient.insert("SEMIO_LANGUAGE".into(), language.into());
    let lookup = |key: &str| ambient.get(&variable_name(key, windows)).and_then(|v| v.to_str().map(str::to_owned));
    at("tool-resolution");
    let resolver = tool_resolver(root, registry, Host::current(executable.as_deref(), &lookup));
    let resolution = match resolver.command(known, Some(requested)).command {
        Some(command) => command,
        None if mode == Preparation::Public && !parsed.capture && executable.is_some() && known["id"] != runtime_name
            && missing::direct_system_tool(known, parsed.tool, platform) => {
            let interrupt = version::PreparationInterrupt::new().or_else(|| deny("cancellationUnobservable", root, parsed.tool))?;
            let (inspected, tried) = resolver.inspect(known, Some(requested));
            if interrupt.interrupted() {
                #[cfg(unix)]
                let signal = interrupt.signal().unwrap_or(2);
                #[cfg(windows)]
                let signal = 2;
                *completed = Some(128 + signal);
                return None;
            }
            match inspected.command {
                Some(command) => command,
                None => {
                    let line = missing::diagnostic(registry, known, platform, language, &tried)
                        .or_else(|| deny("toolUnresolved", root, requested))?;
                    let record = Run::start_build(root, args, env);
                    eprintln!("{line}");
                    if let Some(mut record) = record {
                        record.copy(format!("{line}\n").as_bytes());
                        record.finish(1);
                    }
                    semio_framework_repo_profile::mark("tools.exec.native-missing", Some(requested));
                    *completed = Some(1);
                    return None;
                }
            }
        }
        None => return deny("toolUnresolved", root, requested),
    };
    let program = Path::new(&resolution.path);
    if !program.is_absolute() || (cfg!(windows) && !program.extension().is_some_and(|ext| ext.eq_ignore_ascii_case("exe")))
        || (Some(program) == executable.as_deref() && known["id"] != runtime_name) {
        return deny("programRefused", &resolution.path, requested);
    }
    if known["id"] == "cargo" {
        let toolchain = program.parent().or_else(|| deny("programRefused", program, requested))?;
        let path = path_with_runtime(toolchain, runtime_directory, ambient.get("PATH").map(|value| value.as_os_str()));
        ambient.insert("PATH".into(), path);
    }
    let mut command = Command::new(program);
    command.current_dir(cwd).env_clear().envs(environment(registry, known, ambient, root, windows));
    if let Some(guard) = &guarded {
        if !resolution.prefix.is_empty() || !resolution.suffix.is_empty() { return deny("guardedAffixes", &resolution.path, requested); }
        command.arg(guard).arg(std::process::id().to_string()).env("SEMIO_WORKSPACE_ROOT", root);
    }
    command.args(&resolution.prefix);
    let cargo=if let Some(words)=cargo_tail{
        command.args(&parsed.tail[..parsed.tail.len()-words.len()]);
        Some(CargoChild::new(words,&resolution.suffix))
    }else{command.args(parsed.tail).args(&resolution.suffix);None};
    let receipt = parsed.capture.then(|| capture::Prepared::new(&command, &resolution.prefix, &resolution.suffix,
        known, &registry["messages"], language, parsed.expected.is_some()));
    let workspace=needs_workspace(&known["id"],&runtime_name,&resolution.prefix);
    Some(Prepared{command,cargo,launcher,guarded:guarded.is_some(),workspace,capture:receipt,admission})
}

/// 📦️ Whether a resolved tool runs on the dependency namespace: the launcher runtime itself or a script the runtime executes; native tools such as Cargo never read `node_modules`, so a drifted or detached namespace must not refuse them.
fn needs_workspace(tool:&Value,runtime:&str,prefix:&[String])->bool{tool==runtime||!prefix.is_empty()}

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
    capacity_observation::clear_refusal();
    let env = |name: &str| std::env::var(name).ok();
    let selected=tool_policy::arguments(args,&env,valid_build_options);
    if matches!(selected,Invocation::Unclaimed){return deny("invocationUnclaimed", ".", args.join(" "));}
    let start = version::start_directory(&env).ok().or_else(|| deny("startDirectory", ".", "start directory"))?;
    let root = version::paired_root(&start).ok().flatten().or_else(|| deny("checkoutUnpaired", &start, "package.json workspaces and project.json"))?;
    let parsed=match selected{
        Invocation::Ready(parsed)=>parsed,
        Invocation::Invalid(tool)=>return refuse_usage(root,args,&env,tool),
        Invocation::Unclaimed=>return deny("invocationUnclaimed", ".", args.join(" ")),
    };
    let mut completed = None;
    let prepared = prepare(&parsed,args,root,&env,Preparation::Public,&mut completed);
    if completed.is_some() { return completed; }
    let Prepared{mut command,cargo,launcher,guarded,workspace,capture:receipt,admission}=prepared.or_else(|| {
        let _: Option<()> = deny("preparationUnreasoned", root, format!("{} after {}", parsed.tool, STEP.get()));
        semio_framework_repo_profile::mark("tools.exec.native-refusal", capacity_observation::refusal_code());
        None
    })?;
    if workspace { if let Err(code) = prepare_workspace(root, &launcher, args, &env, false).or_else(|| deny("workspaceUnprepared", root, parsed.tool))? { return Some(code); } }
    let mut record=if admission.is_some()||receipt.is_some(){Run::start_build(root,args,&env)}else{Run::start(root,args,&env)};
    if let Some((_,notice))=&admission{
        eprintln!("{notice}");
        if let Some(record)=&mut record{record.copy(format!("{notice}\n").as_bytes());}
    }
    let _lane=cargo.is_some().then(|| enter_build_lane(&command)).flatten();
    if let Some(receipt)=receipt{
        semio_framework_repo_profile::mark("tools.exec.native-capture",None);
        return Some(match admission{
            Some((admission,_))=>capture::run_admitted(receipt,command,parsed.expected,record,admission,cargo),
            None=>{
                let cancelled=crate::repo_cli::script_runtime::observe_cancellation().or_else(|| deny("cancellationUnobservable", root, parsed.tool))?;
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
    let cwd=cwd.to_str().or_else(||deny("workingDirectoryUnreadable",cwd,tool))?;
    let parsed=Arguments{tool,cwd:Some(cwd),tail,light:true,capture:false,expected:None};
    let env=|name:&str|std::env::var(name).ok();
    let mut completed=None;
    let Prepared{command,..}=prepare(&parsed,args,root,&env,Preparation::Light,&mut completed)?;
    Some(command)
}

/// 📜️ Prepares a registered child under the native command's existing tool and setup policy.
pub(crate) fn prepare_inherited_tool(root:&Path,cwd:&Path,tool:&str,tail:&[String],args:&[String])->Result<Command,i32>{
    let parsed=Arguments{tool,cwd:Some(cwd.to_str().or_else(||deny("workingDirectoryUnreadable",cwd,tool)).ok_or(75)?),tail,light:true,capture:false,expected:None};
    let env=|name:&str|std::env::var(name).ok();
    let mut completed=None;
    let Prepared{command,launcher,workspace,..}=prepare(&parsed,args,root,&env,Preparation::Light,&mut completed).ok_or_else(||completed.unwrap_or(75))?;
    if workspace { prepare_workspace(root,&launcher,args,&env,false).ok_or(75)??; }
    Ok(command)
}

/// 🦀️ Resolves Cargo for the native Cargo command that owns its capacity (the registered adapter of the tool): resolution only, the owner takes the grant itself and no other tool or command is admitted this way.
pub(crate) fn prepare_owned_cargo(root:&Path,cwd:&Path)->Option<Command>{
    let parsed=Arguments{tool:"cargo",cwd:Some(cwd.to_str().or_else(||deny("workingDirectoryUnreadable",cwd,"cargo"))?),tail:&[],light:true,capture:false,expected:None};
    let env=|name:&str|std::env::var(name).ok();
    let Prepared{command,..}=prepare(&parsed,&[],root,&env,Preparation::Owner,&mut None)?;
    Some(command)
}

/// 🐹️ Resolves Go under the verified parent test-file grant without taking another tool grant.
pub(crate) fn prepare_admitted_go_test(root:&Path,cwd:&Path,tail:&[String])->Option<Command>{
    if tail.len()!=2||tail[0]!="test" { return deny("goTestShape",cwd,tail.join(" ")); }
    let parsed=Arguments{tool:"go",cwd:Some(cwd.to_str().or_else(||deny("workingDirectoryUnreadable",cwd,"go"))?),tail,light:true,capture:false,expected:None};
    let env=|name:&str|std::env::var(name).ok();
    let Prepared{command,..}=prepare(&parsed,&[],root,&env,Preparation::GoTest,&mut None)?;
    capacity_observation::verify_test_file_parent(root)?;
    Some(command)
}

/// 🧵️ The cargo lane a build directory names: the `u` root below which `l/<lane>` lies and the lane id, from the first path of the variables that name a build or target directory (the lane is only known by its path here, as `repo tools exec cargo` does not place one).
pub(crate) fn lane_in_path(path:&Path)->Option<(PathBuf,String)>{
    let parts:Vec<_>=path.components().collect();
    let at=parts.windows(3).position(|row| row[0].as_os_str()=="u"&&row[1].as_os_str()=="l"&&!row[2].as_os_str().is_empty())?;
    let root:PathBuf=parts[..=at].iter().collect();
    Some((root,parts[at+2].as_os_str().to_str()?.to_owned()))
}

/// 🫀️ Enters the lane a Cargo build through `repo tools exec` writes into (named by `CARGO_BUILD_BUILD_DIR`, `CARGO_TARGET_DIR` or `CARGO_BUILD_TARGET_DIR` of the command or the process), so its live marker lets the lease-guarded lane removal of every collector see the lane in use for as long as the build runs; `None` when no lane is named.
fn enter_build_lane(command:&Command)->Option<LaneGuard>{
    let named=|name:&str|command.get_envs().find(|(key,_)|*key==std::ffi::OsStr::new(name)).and_then(|(_,value)|value.map(PathBuf::from)).or_else(||std::env::var_os(name).map(PathBuf::from));
    let (root,id)=["CARGO_BUILD_BUILD_DIR","CARGO_TARGET_DIR","CARGO_BUILD_TARGET_DIR"].into_iter().find_map(|name|named(name).and_then(|path|lane_in_path(&path)))?;
    semio_framework_repo_cargo_lanes::enter_lane(&root,&id,None,None,None,None).ok().map(LaneGuard)
}

/// 🔚️ Leaves the lane when the build ends.
struct LaneGuard(semio_framework_repo_cargo_lanes::Entered);
impl Drop for LaneGuard{fn drop(&mut self){self.0.release();}}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
