#!/usr/bin/env python3
"""🔬️ Diagnostic for a throwaway clone only: writes the backtrace of every distinct observed 352-byte allocation to stderr.

Usage: apply.py --root <clone>
"""
import argparse
import pathlib

MEMORY = "🧰️framework/🔨️modules/⏱️trace/🧮️memory/🦀️.rs"
HEAD = "fn record_allocation_event(requested:usize,released:usize){"
PROBE = '''thread_local!{static TRACING:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
static TRACED:std::sync::Mutex<Vec<String>>=std::sync::Mutex::new(Vec::new());
fn trace_block(){TRACING.set(true);{let text=std::backtrace::Backtrace::force_capture().to_string();if let Ok(mut seen)=TRACED.lock(){if seen.len()<12&&!seen.contains(&text){use std::io::Write;let _=writeln!(std::io::stderr(),"BLOCK352\\n{text}");seen.push(text);}}}TRACING.set(false);}
'''

parser = argparse.ArgumentParser()
parser.add_argument("--root", required=True)
arguments = parser.parse_args()
assert pathlib.Path(arguments.root).name == "retire-bt", "the diagnostic goes into its own clone"
path = pathlib.Path(arguments.root) / MEMORY
text = path.read_text()
assert text.count(HEAD) == 1 and "TRACING" not in text
text = text.replace(HEAD, PROBE + HEAD + "if TRACING.get(){return}if requested==352&&THREAD_ALLOCATION_EVENTS.with(|slot|slot.get().is_some()){trace_block()}")
path.write_text(text)
print("applied")
