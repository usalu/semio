import assert from "node:assert/strict";
const root="🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/",out=[];
const once=(s,a,b)=>{assert(a);assert.equal(s.split(a).length,2,a);return s.replace(a,()=>b)};
async function edit(part,fn){let path=root+part,before=globalThis.dashboardPlaygroundPrefix?.get(path)??await Bun.file(path).text(),after=fn(before);assert.notEqual(before,after);out.push([path,before,after]);}
await edit("🎮️registry/🚀️resolve-and-launch/🦀️.rs",s=>{
 const target='                let target = playground_target(&playground.variant, renderer).ok_or_else(|| format!("{}: unknown renderer {renderer:?}", entry.id))?;';
 const mapped='                let owned_renderer = match renderer { "react" => "react", "wgpu-wasm" => "wgpu", "wgpu-native" => "native", _ => return Err(format!("{}: unknown renderer {renderer:?}", entry.id)) };';
 s=once(s,target,mapped);
 s=once(s,'                let mut args = args;\n                if renderer == "wgpu-native" {\n                    if let Some(example) = value_of("example") { args.splice(0..0, ["--example".to_string(), example.to_string()]); }\n                } else {','                if !build_flags.is_empty() || !args.is_empty() { return Err(format!("{}: playground does not accept build flags or extra arguments", entry.id)); }\n                if renderer != "wgpu-native" {');
 return once(s,'("repo".to_string(), tail(vec!["run".into(), format!("@semio-tech/framework-os-dev:{target}")], build_flags, args), self.root.clone(), true)','("repo".to_string(), vec!["dev".into(), "playground".into(), playground.variant.clone(), owned_renderer.into(), "prototype".into()], self.root.clone(), true)');
});
await edit("🎮️registry/📚️registry-record/🦀️.rs",s=>once(s,'pub(super) const PLAYGROUND_OWNER: &str = "@semio-tech/framework-os-dev";\n',''));
await edit("🎮️registry/🩺️check-and-json/🦀️.rs",s=>{const start=s.indexOf('                for renderer in RENDERERS {'),end=s.indexOf('\n            }',start);assert(start>=0&&end>start);return s.slice(0,start)+s.slice(end);});
await edit("🎮️registry/🧪️tests/🔬️unit/🦀️.rs",s=>{
 let start=s.indexOf('#[test]\nfn the_check_reports_a_playground_renderer_whose_build_target_the_graph_lacks()'),end=s.indexOf('#[test]\nfn the_fixture_workspace_passes_its_own_check()',start);assert(start>=0&&end>start);
 const law=['#[test]','fn playgrounds_do_not_require_generated_build_targets() {','    let playgrounds = vec![PlaygroundFacts { variant: "p".into(), plugin: "x".into(), react: 7100, wgpu: 7101, ..Default::default() }];','    let registry = Registry::build(Path::new("/w"), &Facts { playgrounds, ..Default::default() });','    assert!(registry.check().iter().all(|problem| !problem.message.en.contains("project graph does not have")));','    for (renderer, owned) in [("react","react"),("wgpu-wasm","wgpu"),("wgpu-native","native")] {','        let launch=resolve(&registry,"playground:p",&request(&[("renderer",renderer)],&[],&[]));','        assert_eq!(launch.processes[0].args, ["dev","playground","p",owned,"prototype"]);','    }','    assert!(registry.resolve_with("playground:p", &request(&[], &["--unsupported"], &[]), RunPolicy::default()).is_err());','}',''].join('\n');
 s=s.slice(0,start)+law+s.slice(end);
 s=once(s,'(Some("tower"), Some("@semio-tech/framework-os-dev:dev-shell-react-prototype"))','(Some("tower"), Some("prototype"))');
 s=once(s,'["run", "@semio-tech/framework-os-dev:run-shell-native-prototype", "--", "--example", "tower"]','["dev", "playground", "shell", "native", "prototype"]');return s;
});
await edit("🧪️tests/🎮️registry/🟦️.ts",s=>{
 let lines=s.split('\n'),target=lines.find(x=>x.startsWith('  const target = renderer === "react" ?')),effects=lines.find(x=>x.includes('const effects=apply(axesFor("dev",[],true,true)')&&x.includes('args ='));
 s=once(s,target+'\n'+effects,'  const effects=apply(axesFor("dev",[],true,true),chosen,{},env);\n  if(effects.buildFlags.length||effects.args.length||extra.length)throw failure("playground does not accept build flags or extra arguments");\n  const args = ["dev", "playground", variant, renderer === "wgpu-native" ? "native" : renderer === "wgpu-wasm" ? "wgpu" : "react", "prototype"];');
 s=once(s,'    if (renderer === "wgpu-native") args.push("--", "--example", slug);\n','');
 const first=s.indexOf("function comparable(process: Json, playground: boolean): Json {");const end=s.indexOf("\n\n/** 🔗️ A launch",first);assert(first>=0&&end>first);return s.slice(0,first)+s.slice(end);
});
await edit("🧪️tests/🌳️command-tree-projection/🥒️.feature",s=>s.replace('runs its registered build target','runs its owned playground route').replace('the dashboard runs <target> through Nx','the dashboard runs the owned <target> playground renderer').replace('dev-variant-react-prototype','react').replace('dev-variant-wgpu-prototype','wgpu').replace('run-variant-native-prototype','native'));
await edit("🧪️tests/🌳️command-tree-projection/🦀️.rs",s=>{
 s=once(s,'text.strip_prefix("the dashboard runs ").and_then(|rest| rest.strip_suffix(" through Nx"))','text.strip_prefix("the dashboard runs the owned ").and_then(|rest| rest.strip_suffix(" playground renderer"))');
 s=once(s,'let target = semio_framework_repo_dashboard_registry::playground_target("variant", &renderer).ok_or_else(|| format!("unknown renderer {renderer}"))?;','let target = match renderer.as_str() { "react" => "react", "wgpu-wasm" => "wgpu", "wgpu-native" => "native", _ => return Err(format!("unknown renderer {renderer}")) }.to_string();');
 const a='let expected_args: Vec<String> = if native { vec!["run".into(), format!("@semio-tech/framework-os-dev:{target}"), "--".into(), "--example".into(), "second".into()] } else { vec!["run".into(), format!("@semio-tech/framework-os-dev:{target}")] };';
 s=once(s,a,'let expected_args: Vec<String> = vec!["dev".into(), "playground".into(), "variant".into(), target.clone(), "prototype".into()];');
 s=once(s,'    let native = renderer == "wgpu-native";\n','');return once(s,'if native == locked.is_some() || (!native && locked.as_deref() != Some("second")) {','if locked.as_deref() != Some("second") {');
});
await edit("🔮️oracles/🗺️registry-resolver/🟦️.ts",s=>{
 const start=s.indexOf('  private playground(variant: string, selection: Selection): Resolved {'),end=s.indexOf('\n  }\n}',start);assert(start>=0&&end>start);
 const body=['  private playground(variant: string, selection: Selection): Resolved {',
 '    const entry = this.playgrounds.find((candidate) => candidate.variant === variant);',
 '    if (!entry) throw new Error("playground is not in the catalog");',
 '    const effects:Effects={env:{},buildFlags:[],args:[],values:{}};for(const parameter of this.applicableAxes("dev",[],"playground"))this.effect(parameter,selection.parameters[parameter.id],effects);',
 '    if(effects.buildFlags.length||effects.args.length||selection.extraArgs.length)throw new Error("playground does not accept build flags or extra arguments");',
 '    const renderer=String(selection.parameters.renderer??"react"),owned=renderer==="wgpu-native"?"native":renderer==="wgpu-wasm"?"wgpu":"react",key=renderer==="react"?"react":"wgpu";',
 '    const slot=selection.parameters["user-slot"]===undefined?undefined:Number(selection.parameters["user-slot"]),port=slot===undefined?entry.ports[key]:entry.userPorts?.[key]?.[slot-1];',
 '    if(port===undefined)throw new Error("playground has no selected port");',
 '    const env:Record<string,string>={SEMIO_PLUGIN:variant,SEMIO_RENDERER:key,S_OS_PORT:String(port),...(entry.app?{SEMIO_APP_ID:entry.app,VITE_SEMIO_APP_ID:entry.app}:{})};',
 '    if(selection.parameters.example!==undefined){env.PLAYGROUND_LOCKED_EXAMPLE_ID=String(selection.parameters.example);env.VITE_SEMIO_LOCKED_EXAMPLE=String(selection.parameters.example);}',
 '    if(selection.parameters["app-role"]!==undefined)env.SEMIO_APP_ROLE=String(selection.parameters["app-role"]);',
 '    const flag=(name:string,fallback:boolean)=>selection.parameters[name]===undefined?fallback:String(selection.parameters[name])==="true";',
 '    let ready:Resolved["ready"]|undefined;',
 '    if(renderer!=="wgpu-native"){if(entry.hub&&flag("hub",false))env.S_HUB_URL=entry.hub;if(entry.localOnly&&flag("local-only",false))env.S_LOCAL_ONLY="1";const directory=slot===undefined?entry.dataDir:entry.userDataDir?.replace("{N}",String(slot));if(flag("data",true)&&directory)env.S_DATA_DIR=this.root+"/"+directory;} Object.assign(env,effects.env,selection.env??{});if(renderer!=="wgpu-native")ready={port:Number(env.S_OS_PORT),path:selection.parameters["app-role"]==="viewer"&&entry.viewerPath?entry.viewerPath:""};',
 '    return {cmd:"repo",args:["dev","playground",variant,owned,"prototype"],env,cwd:"",ready,requires:[],longRunning:true};',
 '  }'].join('\n');
 return s.slice(0,start)+body+s.slice(end+4);
});
await edit("🧪️tests/🗺️coverage/🟦️.ts",s=>{s=once(s,'const PLAYGROUND_ENTRY = "<playground-entry>";\n','');s=once(s,'function projectProcess(roots: string[], id: string, resolved: Resolved): Json {','function projectProcess(roots: string[], _id: string, resolved: Resolved): Json {');return once(s,'  const args = id.startsWith("playground:") ? ["repo", "run", PLAYGROUND_ENTRY] : resolved.args.flatMap(normal).map(hide);','  const args = resolved.args.flatMap(normal).map(hide);');});
await edit("🧪️tests/🗺️coverage/🦀️.rs",s=>{s=once(s,'    const PLAYGROUND_ENTRY: &str = "<playground-entry>";\n','');const start=s.indexOf('    /// 🏷️ Whether an argument list names the entry target of a playground variant.'),end=s.indexOf('    /// 🔬️ One process',start);assert(start>=0&&end>start);s=s.slice(0,start)+s.slice(end);let a=s.split('\n').find(x=>x.includes('let args = if item.str("commandId").starts_with("playground:")'));return once(s,a,'        let args = args.iter().flat_map(|word| normal(word)).map(|word| hide(&word)).collect();');});
for(const[p,,a]of out){if(p.endsWith('.rs')){const r=Bun.spawnSync(['/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustfmt','--edition','2024','--config','skip_children=true','--emit','stdout'],{stdin:Buffer.from(a),stdout:'ignore',stderr:'pipe'});assert.equal(r.exitCode,0,p+' '+r.stderr.toString())}else if(p.endsWith('.ts')) new Bun.Transpiler({loader:'ts'}).transformSync(a)}
assert(!Bun.argv.includes('--apply'));export const plannedEdits=out;console.log('Dashboard direct playground registry and independent fixture projection staged.');
