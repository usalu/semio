"""🚥️ Writes `core.json`, the replacements of the command line core; run `python3 -I core.py`, then `convert.py core.json`."""
import json, pathlib

R = "⌨️cli/🧭️repo-cli/"
O = "semio_framework_repo_outcome::"
edits = []


def edit(file, old, new, count=1):
    edits.append({"file": file, "old": old, "new": new, "count": count})


def exit_of(name):
    return f"{O}Outcome::{name}.exit()"


F = R + "🎮️command-framework/🦀️.rs"
edit(F, "use semio_framework_repo_cli_event_stream::{graphql_events, render, Event, Format, EXIT_OK};", "use semio_framework_repo_cli_event_stream::{graphql_events, render, Event, Format};")
edit(F, "/// ⚙️ The persistent settings every verb reads.", """impl CliError {
    /// 🚦️ The outcome this error stands for.
    pub fn outcome(&self) -> semio_framework_repo_outcome::Outcome {
        use semio_framework_repo_outcome::Outcome;
        match self { Self::InvalidOperand(_) => Outcome::Usage, Self::Message(_) => Outcome::Failed, Self::Exit(code) => Outcome::of(*code) }
    }
}

/// ⚙️ The persistent settings every verb reads.""")
edit(F, "        Err(CliError::Exit(2))", f"        Err(CliError::Exit({exit_of('Usage')}))")
edit(F, "        events.push(Event::finish(EXIT_OK, \"ok\"));", f"        events.push(Event::finish({exit_of('Done')}, \"ok\"));")
edit(F, "    /// 💬️ A string flag, empty when it is not visible.", """    /// 🗣️ The voice of the request: its explicit language, else what the process environment chose.
    pub fn voice(&self) -> semio_framework_repo_outcome::Voice {
        use semio_framework_repo_outcome::Voice;
        self.parsed.explicit_language().map_or_else(|| Voice::of_process(&[]), Voice::of_code)
    }

    /// 💬️ A string flag, empty when it is not visible.""")

W = R + "🚦️verbs/🧼️workspace-verbs/🦀️.rs"
edit(W, "use semio_framework_repo_cli_event_stream::{EXIT_CANCELED, EXIT_ERROR};", "use semio_framework_repo_outcome::Outcome;")
edit(W, """fn language(invocation: &Invocation<'_>) -> &'static str {
    invocation.control().map_or("en", |control| control.language)
}""", """fn text(invocation: &Invocation<'_>, key: &str, values: &[(&str, &str)]) -> String {
    invocation.voice().render(|language| agent_clients::text(key, language, values))
}""")
edit(W, "    let language = language(invocation);\n    let root = invocation.root();\n    match", "    let root = invocation.root();\n    match")
edit(W, """invocation.println(&agent_clients::text("writeCurrent", language, &[]));""", """let line = text(invocation, "writeCurrent", &[]);
                invocation.println(&line);""")
edit(W, """for path in changed { invocation.println(&agent_clients::text("wrote", language, &[("path", path)])); }""", """for path in changed {
                let line = text(invocation, "wrote", &[("path", &path)]);
                invocation.println(&line);
            }""")
edit(W, """let line = agent_clients::text(if entry.missing { "missing" } else { "drift" }, language, &[("path", entry.path), ("client", entry.client)]);""", """let line = text(invocation, if entry.missing { "missing" } else { "drift" }, &[("path", &entry.path), ("client", &entry.client)]);""")
edit(W, "return Err(CliError::Exit(EXIT_ERROR)); }\n            invocation.println(&agent_clients::text(\"match\", language, &[]));", "return Err(CliError::Exit(Outcome::Failed.exit())); }\n            let line = text(invocation, \"match\", &[]);\n            invocation.println(&line);")
edit(W, """let _ = writeln!(invocation.err, "{}", agent_clients::text("usage", language, &[]));
            Err(CliError::Exit(EXIT_ERROR))""", """let line = text(invocation, "usage", &[]);
            let _ = writeln!(invocation.err, "{line}");
            Err(CliError::Exit(Outcome::Usage.exit()))""")
edit(W, "Err(cleanup::Stop::Cancelled) => Err(CliError::Exit(EXIT_CANCELED)),", "Err(cleanup::Stop::Cancelled) => Err(CliError::Exit(Outcome::Cancelled.exit())),")

S = R + "🚦️verbs/⚖️statute-verbs/🦀️.rs"
edit(S, "use semio_framework_repo_cli_event_stream::{Event, Format, EXIT_CANCELED, EXIT_OK};", "use semio_framework_repo_cli_event_stream::{Event, Format};")
edit(S, "CliError::Exit(EXIT_CANCELED)", f"CliError::Exit({exit_of('Cancelled')})")
edit(S, "Event::finish(EXIT_OK, \"ok\")", f"Event::finish({exit_of('Done')}, \"ok\")")

E_ = "⌨️cli/📡️event-stream/🦀️.rs"
edit(E_, """/// 🚦️ The exit code of a successful stream.
pub const EXIT_OK: i32 = 0;
/// 💥️ The exit code of a failed stream.
pub const EXIT_ERROR: i32 = 1;
/// ❓️ The exit code of a misused command.
pub const EXIT_USAGE: i32 = 2;
/// 🛑️ The exit code of a cancelled stream.
pub const EXIT_CANCELED: i32 = 130;

""", "")

X = R + "🚦️verbs/📦️export/🦀️.rs"
edit(X, "CliError::Exit(130)", f"CliError::Exit({exit_of('Cancelled')})")

L = R + "🦀️.rs"
edit(L, "script_runtime::observe_cancellation() else { return Some(2); };", f"script_runtime::observe_cancellation() else {{ return Some({exit_of('Unavailable')}); }};")
edit(L, "Outcome::Refused(message) => { eprintln!(\"{message}\"); return Some(2); }", f"Outcome::Refused(message) => {{ eprintln!(\"{{message}}\"); return Some({exit_of('Refused')}); }}")
edit(L, "Outcome::RefusedPlan { output, notices } => (output, notices, false, 2),", f"Outcome::RefusedPlan {{ output, notices }} => (output, notices, false, {exit_of('Refused')}),")
edit(L, "Outcome::Cancelled => return Some(130),", f"Outcome::Cancelled => return Some({exit_of('Cancelled')}),")
edit(L, "{ return Some(130); }\n        }\n        let mut diagnostics", f"{{ return Some({exit_of('Cancelled')}); }}\n        }}\n        let mut diagnostics")
edit(L, "return Some(1); } }\n        if channel.is_none()", f"return Some({exit_of('Failed')}); }} }}\n        if channel.is_none()")
edit(L, "\"{output}\").is_err() { return Some(1); }", f"\"{{output}}\").is_err() {{ return Some({exit_of('Failed')}); }}")
edit(L, "Outcome::Cancelled => Some(130),\n        }", f"Outcome::Cancelled => Some({exit_of('Cancelled')}),\n        }}")

X_ = R + "📊️execution-status/🦀️.rs"
edit(X_, "if let Err(error) = status::adopt_policy(root) { eprintln!(\"{error}\"); return Some(1); }", f"if let Err(error) = status::adopt_policy(root) {{ eprintln!(\"{{error}}\"); return Some({exit_of('Failed')}); }}")
edit(X_, "Err(error) => { eprintln!(\"{error}\"); return Some(1); }", f"Err(error) => {{ eprintln!(\"{{error}}\"); return Some({exit_of('Failed')}); }}")

P = R + "🪪️session/🦀️.rs"
edit(P, "Err(error) => { eprintln!(\"{error}\"); return Some(2); }", f"Err(error) => {{ eprintln!(\"{{error}}\"); return Some({exit_of('Usage')}); }}")


P_ = R + "🚀️run-and-projection/🦀️.rs"
edit(P_, "use semio_framework_repo_cli_event_stream::{go_json, graphql_events, render, Event, Format, EXIT_ERROR, EXIT_OK};", "use semio_framework_repo_cli_event_stream::{go_json, graphql_events, render, Event, Format};\nuse semio_framework_repo_outcome::{Outcome, Voice};")
edit(P_, "    run_on_root(argv, &mut stdout, &mut stderr, is_tty, selected, true)\n}", """    run_on_root(argv, &mut stdout, &mut stderr, is_tty, selected, true, None)
}

/// 🧲️ Runs one invocation in this process under the caller's control; every byte goes to the given streams.
pub fn run_captured(argv: &[String], root: &std::path::Path, control: semio_framework_repo_cli_command_framework::CommandControl, out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    run_on_root(argv, out, err, false, Some(root), false, Some(control))
}""")
edit(P_, "    run_on_root(argv, out, err, is_tty, None, false)", "    run_on_root(argv, out, err, is_tty, None, false, None)")
edit(P_, "selected_root: Option<&std::path::Path>, process: bool) -> i32 {", "selected_root: Option<&std::path::Path>, process: bool, attached: Option<semio_framework_repo_cli_command_framework::CommandControl>) -> i32 {")
edit(P_, """            let _ = writeln!(err, "{message}");
            return EXIT_ERROR;
        }
    };
    if selected_root.is_some()""", """            let _ = writeln!(err, "{message}");
            return Outcome::Usage.exit();
        }
    };
    if selected_root.is_some()""")
edit(P_, """        let _ = writeln!(err, "--repo specified twice / --repo zweimal angegeben");
        return EXIT_ERROR;""", """        let voice = parsed.explicit_language().map_or_else(|| Voice::of_process(argv), Voice::of_code);
        let _ = writeln!(err, "{}", voice.say("--repo specified twice", "--repo zweimal angegeben"));
        return Outcome::Usage.exit();""")
edit(P_, """                Err(message)=>{let _=writeln!(err,"{message}");return 2;}
            };
            let _=writeln!(err,"{}",super::help::unknown_domain_command(&parsed,word,language));
            return EXIT_ERROR;""", """                Err(message)=>{let _=writeln!(err,"{message}");return Outcome::Usage.exit();}
            };
            let _=writeln!(err,"{}",super::help::unknown_domain_command(&parsed,word,language));
            return Outcome::Usage.exit();""")
edit(P_, """            Ok(help) => { let _ = writeln!(out, "{help}"); EXIT_OK }
            Err(message) => { let _ = writeln!(err, "{message}"); 2 }""", """            Ok(help) => { let _ = writeln!(out, "{help}"); Outcome::Done.exit() }
            Err(message) => { let _ = writeln!(err, "{message}"); Outcome::Usage.exit() }""")
edit(P_, """            Err(message) => { let _ = writeln!(err, "{message}"); return 2; }
        };
        let _ = out.write_all(help.as_bytes());
        return EXIT_OK;""", """            Err(message) => { let _ = writeln!(err, "{message}"); return Outcome::Usage.exit(); }
        };
        let _ = out.write_all(help.as_bytes());
        return Outcome::Done.exit();""")
edit(P_, """            let _ = writeln!(err, "{message}");
            return 2;
        }
    }
    let selected = parsed.selected();""", """            let _ = writeln!(err, "{message}");
            return Outcome::Usage.exit();
        }
    }
    let selected = parsed.selected();""")
edit(P_, "let Some(action) = selected.action else { return EXIT_ERROR; };", "let Some(action) = selected.action else { return Outcome::Usage.exit(); };")
edit(P_, """let current = match std::env::current_dir() { Ok(path) => path, Err(error) => { let _ = writeln!(err, "{error}"); return EXIT_ERROR; } };""", """let current = match std::env::current_dir() { Ok(path) => path, Err(error) => { let _ = writeln!(err, "{error}"); return Outcome::Unavailable.exit(); } };""")
edit(P_, """select_repo_root(&current, selection) { Ok(path) => path, Err(error) => { let _ = writeln!(err, "{error}"); return EXIT_ERROR; } };""", """select_repo_root(&current, selection) { Ok(path) => path, Err(error) => { let _ = writeln!(err, "{error}"); return Outcome::Usage.exit(); } };""")
edit(P_, "let control = if blocker_table || process &&", "let control = if attached.is_some() { attached } else if blocker_table || process &&")
edit(P_, """            Err(error) => { let _ = writeln!(err, "{error}"); return EXIT_ERROR; }
        };
        let Some(cancelled)""", """            Err(error) => { let _ = writeln!(err, "{error}"); return Outcome::Usage.exit(); }
        };
        let Some(cancelled)""")
edit(P_, """            let _ = writeln!(err, "{name} requires process cancellation / {name} benötigt Prozessabbruch");
            return EXIT_ERROR;""", """            let voice = Voice::of_code(language);
            let _ = writeln!(err, "{name}: {}", voice.say("process cancellation is not available", "Prozessabbruch ist nicht verfügbar"));
            return Outcome::Unavailable.exit();""")
edit(P_, "        Ok(()) => EXIT_OK,\n        Err(CliError::InvalidOperand(operand))", "        Ok(()) => Outcome::Done.exit(),\n        Err(CliError::InvalidOperand(operand))")
edit(P_, """            let _ = writeln!(invocation.err, "{message}");
            EXIT_ERROR
        }
        Err(CliError::Exit(code)) => code,
        Err(CliError::Message(message)) => {
            let _ = writeln!(invocation.err, "{message}");
            EXIT_ERROR
        }""", """            let _ = writeln!(invocation.err, "{message}");
            Outcome::Usage.exit()
        }
        Err(CliError::Exit(code)) => code,
        Err(CliError::Message(message)) => {
            let _ = writeln!(invocation.err, "{message}");
            Outcome::Failed.exit()
        }""")
edit("⌨️cli/🧭️repo-cli/🦀️.rs", "run_selected, test_verb_lines_json", "run_captured, run_selected, test_verb_lines_json")

D = "⌨️cli/🚦️dispatcher/🦀️.rs"
edit(D, """            eprintln!("Repository installation unavailable / Repository-Installation nicht verfügbar: {error}");
            std::process::exit(2);""", """            let voice = semio_framework_repo_outcome::Voice::of_process(&[]);
            eprintln!("{}: {error}", voice.say("Repository installation unavailable", "Repository-Installation nicht verfügbar"));
            std::process::exit(semio_framework_repo_outcome::Outcome::Unavailable.exit());""")

E2 = "⌨️cli/🚪️entrypoint/🦀️.rs"
edit(E2, "use semio_framework_repo_cli::repo_cli::{self, entrypoint};", "use semio_framework_repo_cli::repo_cli::{self, entrypoint};\nuse semio_framework_repo_outcome::{Outcome, Voice};")
edit(E2, """        eprintln!("The cache gc --lease route is not supported. / Der Pfad cache gc --lease wird nicht unterstützt.");
        finish(2);""", """        eprintln!("{}", Voice::of_process(&argv).say("The cache gc --lease route is not supported.", "Der Pfad cache gc --lease wird nicht unterstützt."));
        finish(Outcome::Usage.exit());""")
edit(E2, "        finish(0);\n    }\n    entrypoint::order_repository_prefix", "        finish(Outcome::Done.exit());\n    }\n    entrypoint::order_repository_prefix")
edit(E2, "        eprintln!(\"{}\", fault.line());\n        finish(4);", "        eprintln!(\"{}\", fault.line());\n        finish(Outcome::NeedsConsent.exit());")
edit(E2, """            eprintln!("This command needs Unicode arguments. / Dieser Befehl benötigt Unicode-Argumente.");
            2""", """            eprintln!("{}", Voice::of_process(&argv).say("This command needs Unicode arguments.", "Dieser Befehl benötigt Unicode-Argumente."));
            Outcome::Usage.exit()""")
edit(E2, "Err(error) => { eprintln!(\"{error}\"); 1 }", "Err(error) => { eprintln!(\"{error}\"); Outcome::Failed.exit() }")
edit(E2, "            Ok(()) => 0,\n", "            Ok(()) => Outcome::Done.exit(),\n")
edit(E2, "let Some(stop) = repo_cli::observe_cache_verification_cancellation() else { std::process::exit(2); };", "let Some(stop) = repo_cli::observe_cache_verification_cancellation() else { std::process::exit(Outcome::Unavailable.exit()); };", count="any")
edit(E2, "        } else { std::process::exit(2); }\n", "        } else { std::process::exit(Outcome::Unavailable.exit()); }\n")
edit(E2, "        }\n        std::process::exit(2);\n    }\n    if original.len() == 1 && original[0] == \"--render-tool-verification-v1\"", "        }\n        std::process::exit(Outcome::Unavailable.exit());\n    }\n    if original.len() == 1 && original[0] == \"--render-tool-verification-v1\"")
edit(E2, "        let code = repo_cli::observe_cache_verification_cancellation().and_then(|stop| semio_framework_process_checkout_stamps::worker::try_run(original, &stop));\n        std::process::exit(code.unwrap_or(2));\n", "        let Some(stop) = repo_cli::observe_cache_verification_cancellation() else { std::process::exit(Outcome::Unavailable.exit()); };\n        std::process::exit(semio_framework_process_checkout_stamps::worker::try_run(original, &stop).unwrap_or(Outcome::Usage.exit()));\n")
edit(E2, "            .and_then(|stop| semio_framework_repo_dependency_ownership::worker::try_run(original, &stop));\n        std::process::exit(code.unwrap_or(2));\n", "            .and_then(|stop| semio_framework_repo_dependency_ownership::worker::try_run(original, &stop));\n        std::process::exit(code.unwrap_or(Outcome::Unavailable.exit()));\n")
edit("⌨️cli/🧪️tests/🚦️native-startup/🦀️.rs", "#[cfg(target_os = \"macos\")]\n#[test]\nfn the_operating_system_confirms_reads_and_processes", "#[test]\nfn declined_checkout_generation_arguments_are_a_usage_outcome() {\n    let (root, _) = fixture();\n    for arguments in [&[\"--checkout-generation-v0\"][..], &[\"--checkout-generation-v1\", \"extra\"][..]] {\n        let mut command = Command::new(env!(\"CARGO_BIN_EXE_repo\"));\n        command.args(arguments).current_dir(root).env(\"SEMIO_WORKSPACE_ROOT\", root).env(\"SEMIO_REPO_SELF_REINSTALL\", \"off\");\n        let home = confine(&mut command);\n        let output = command.output().expect(\"start\");\n        let _ = std::fs::remove_dir_all(&home);\n        assert_eq!(output.status.code(), Some(2), \"{arguments:?}: {}\", String::from_utf8_lossy(&output.stderr));\n        assert!(output.stdout.is_empty(), \"{arguments:?}\");\n    }\n}\n\n#[cfg(target_os = \"macos\")]\n#[test]\nfn the_operating_system_confirms_reads_and_processes")
edit(E2, "        }\n        std::process::exit(2);\n    }\n}\n", "        }\n        std::process::exit(Outcome::Unavailable.exit());\n    }\n}\n")
edit(E2, "        std::process::exit(0);\n", "        std::process::exit(Outcome::Done.exit());\n", "any")
edit(E2, "    eprintln!(\"{text}\");\n    finish(2)", "    eprintln!(\"{text}\");\n    finish(Outcome::Usage.exit())")
edit(E2, """            eprintln!("Repository installation unavailable / Repository-Installation nicht verfügbar: {error}");
            finish(2);""", """            eprintln!("{}: {error}", Voice::of_process(&[]).say("Repository installation unavailable", "Repository-Installation nicht verfügbar"));
            finish(Outcome::Unavailable.exit());""")
edit(E2, """        eprintln!("Repository build backend unavailable. Prepare the retained launcher with: {install} / Repository-Build-Backend fehlt. Bereite den Starter vor mit: {install}");
        return 2;""", """        eprintln!("{}: {install}", Voice::of_process(&[]).say("Repository build backend unavailable. Prepare the retained launcher with", "Repository-Build-Backend fehlt. Bereite den Starter vor mit"));
        return Outcome::Unavailable.exit();""")
edit(E2, """            eprintln!("Cannot start {} / Start fehlgeschlagen: {error}", program.display());
            2""", """            eprintln!("{} {}: {error}", Voice::of_process(&[]).say("Cannot start", "Start fehlgeschlagen:"), program.display());
            Outcome::Unavailable.exit()""")

K = R + "🏃️script-runtime/🅿️parking/🚪️door/🦀️.rs"
edit(K, "use serde_json::Value;", "use semio_framework_repo_outcome::{Outcome as Exited, Voice};\nuse serde_json::Value;")
edit(K, "fn say(language: &str, text: (&str, &str)) -> String { if language == \"de\" { text.1 } else { text.0 }.to_owned() }\n\n", "")
edit(K, "    let language = env(\"SEMIO_LANGUAGE\").unwrap_or_default();", "    let voice = Voice::choose(args, env, semio_framework_runtime_language::system_languages).unwrap_or(Voice::Both);")
edit(K, "eprintln!(\"{}\", say(&language, PARKED)); }", "eprintln!(\"{}\", voice.say(PARKED.0, PARKED.1)); }")
edit(K, """    let message = match super::wait(&ledger, &limits, &me, cancelled) {
        Outcome::Go => return None,
        Outcome::Refused { limit } => say(&language, FULL).replace("{limit}", &limit.to_string()),
        Outcome::PublicationFailed => say(&language, UNAVAILABLE),
        Outcome::ObservationFailed => say(&language, UNREADABLE),
        Outcome::Cancelled | Outcome::Abandoned => return Some(130),
    };
    eprintln!("{message}");
    Some(75)""", """    let (message, ended) = match super::wait(&ledger, &limits, &me, cancelled) {
        Outcome::Go => return None,
        Outcome::Refused { limit } => (voice.say(FULL.0, FULL.1).replace("{limit}", &limit.to_string()), Exited::Deferred),
        Outcome::PublicationFailed => (voice.say(UNAVAILABLE.0, UNAVAILABLE.1), Exited::Unavailable),
        Outcome::ObservationFailed => (voice.say(UNREADABLE.0, UNREADABLE.1), Exited::Unavailable),
        Outcome::Cancelled | Outcome::Abandoned => return Some(Exited::Cancelled.exit()),
    };
    eprintln!("{message}");
    Some(ended.exit())""")

U = "📚️library/🏗️build/🧩️units/⌨️command/🚏️plan/🚪️public/🦀️.rs"
edit(U, "exec::DEFERRED=>Some(2),", f"exec::DEFERRED=>Some({exit_of('Deferred')}),")

edit(E_, "events.push(Event::finish(EXIT_OK, \"ok\"));", f"events.push(Event::finish({exit_of('Done')}, \"ok\"));")
edit(E_, "events.push(Event::finish(EXIT_ERROR, \"error\"));", f"events.push(Event::finish({exit_of('Failed')}, \"error\"));")

here = pathlib.Path(__file__).resolve().parent
crates = [E_.replace("🦀️.rs", "📦️packages/🦀️rust/Cargo.toml"), R + "🎮️command-framework/📦️packages/🦀️rust/Cargo.toml", "⌨️cli/📦️packages/🦀️rust/Cargo.toml", R + "🚦️verbs/📦️packages/🦀️rust/Cargo.toml"]
import sys
if "--apply" not in sys.argv:
    print("checked, nothing written (--apply writes)")
    sys.exit(0)
(here / "core.json").write_text(json.dumps({"edits": edits, "crates": crates}, ensure_ascii=False, indent=1) + "\n", encoding="utf8")
