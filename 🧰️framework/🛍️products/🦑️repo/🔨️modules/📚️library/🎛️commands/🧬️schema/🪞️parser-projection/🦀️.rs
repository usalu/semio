//! 🪞️ Native `schema parsers report|apply|check`: projects the JSON Schema exports of a scope into the other formats its module provides: the GraphQL type, the protobuf message, the TypeScript type and its typed `parse<Export>` entry point.
//!
//! Execution contract: every export must exist in every format the scope provides. The normative JSON Schema already states the contract, so each projection is derivable from it. It never invents a Rust type: a Rust entity that exists nowhere is reported.
//! `closing` limits the TypeScript pass to the parsers existing code already calls but never declared; `replace` regenerates the named parsers that exist but are wrong; `restate` regenerates every parser the audit finds drifted for the named reasons.
//! The freshness gate (`check`) fails on a write the closing projection would still make, a call that dangles, a parser that only calls itself, a schema-typed map read as an opaque object, a parser that accepts an unknown property its schema refuses, any other parser that differs from its projection, and a call of `<prefix>Closed` that no helper block defines.
//! Documented limits: a schema property named like an array index cannot keep its document order, so its export is refused; integers beyond 2^53 stay exact, other floats print in JavaScript form; the tracked and untracked files are listed through git, a tree that is no work tree is walked instead.
//! Approximation: the JavaScript regular expressions of the source scans run on the in-repository engine `semio_framework_repo_js_regex`; offsets are UTF-8 bytes where the TypeScript counts UTF-16 code units, which only changes how far apart two offsets are, never their order.
//! @see ../🟦️.ts
//! @see ../../🟦️.ts

#[path = "📖️declared-types/🦀️.rs"]
pub mod declared_types;
#[path = "🗂️documents/🦀️.rs"]
pub mod documents;
#[path = "🚪️guard-helpers/🦀️.rs"]
pub mod guard_helpers;
pub use semio_framework_repo_schema_json_text as json_text;
#[path = "✍️leaf-writer/🦀️.rs"]
pub mod leaf_writer;
#[path = "📍️parser-files/🦀️.rs"]
pub mod parser_files;
#[path = "🧾️parser-render/🦀️.rs"]
pub mod parser_render;
#[path = "📐️type-render/🦀️.rs"]
pub mod type_render;
pub use semio_framework_repo_schema_parsers_unowned as unowned;
#[path = "🎯️projection/🦀️.rs"]
pub mod projection;

use semio_framework_repo_command_context::Context;
use std::io::Write;

pub use projection::{audit_leaves, check_parsers, parse_projection_arguments, project_parsers, render_parser_check, render_projection_report, Arguments, DriftReason, ParserAudit, ParserCheck, ParserDrift, Probe, ProjectionOptions, ProjectionReport};

/// ▶️ Runs the subcommand named by the first argument and returns the exit code.
pub fn run(context: &Context<'_>, args: &[String], out: &mut dyn Write, err: &mut dyn Write) -> i32 {
    let rest = args.get(1..).unwrap_or(&[]);
    let root = context.root.to_string_lossy().replace('\\', "/");
    let err = std::cell::RefCell::new(err);
    let fail = |failure: &json_text::Failure| { let _ = writeln!(err.borrow_mut(), "[schema parsers] {}", context.say(failure.en.clone(), failure.de.clone())); 1 };
    let arguments = match parse_projection_arguments(rest) { Ok(arguments) => arguments, Err(failure) => return fail(&failure) };
    if arguments.command == "apply" && !arguments.closing && arguments.replace.is_empty() && arguments.restate.is_empty() && arguments.distribute.is_empty() && !arguments.all {
        return fail(&json_text::Failure::new("apply without --closing, --replace, --restate or --distribute would project every undeclared export in every format; pass --all to do that on purpose.", "apply ohne --closing, --replace, --restate oder --distribute würde jeden nicht deklarierten Export in jedem Format projizieren; mit --all geschieht das absichtlich."));
    }
    let seen = std::cell::Cell::new(0usize);
    let progress = |module: &str| {
        seen.set(seen.get() + 1);
        if seen.get() % 250 == 0 { let _ = writeln!(err.borrow_mut(), "[schema parsers] {}", context.say(format!("{} modules, at {module}", seen.get()), format!("{} Module, bei {module}", seen.get()))); }
    };
    let cancelled = || context.stopped();
    let probe = Probe { cancelled: &cancelled, progress: &progress };
    let outcome: Result<(String, i32), json_text::Failure> = if arguments.command == "check" {
        let scopes: Option<Vec<String>> = if rest.iter().any(|token| token == "--under") { Some(vec![arguments.under.clone()]) } else { None };
        check_parsers(&root, scopes.as_deref(), None, &probe).map(|check| (render_parser_check(&check), if check.ok { 0 } else { 1 }))
    } else {
        project_parsers(&ProjectionOptions::from_arguments(&root, &arguments), &probe).map(|report| (render_projection_report(&report), 0))
    };
    match outcome {
        Ok((text, code)) => { let _ = out.write_all(text.as_bytes()); code }
        Err(failure) if failure.cancelled => context.cancel(&mut **err.borrow_mut(), "schema parsers"),
        Err(failure) => fail(&failure),
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
