#!/usr/bin/env python3
"""🔬️ Prints a backtrace where a Source's return ledger first records more work than it holds. Usage: python3 <this file> <tree root>"""
import pathlib,sys
f=pathlib.Path(sys.argv[1])/'🧰️framework/🔨️modules/🧵️job/📬️outcome/🪙️budget/🦀️.rs';s=f.read_text()
old='if let Some(issue)=issue{let(kind,message)=issue.failure();if self.failure.is_none(){'
if s.count(old)!=1:sys.exit(f"{f}: {s.count(old)} matches")
f.write_text(s.replace(old,old+'eprintln!("WORKPROBE issue {issue:?} units {work} total {}\\n{}",self.work,std::backtrace::Backtrace::force_capture());'))
