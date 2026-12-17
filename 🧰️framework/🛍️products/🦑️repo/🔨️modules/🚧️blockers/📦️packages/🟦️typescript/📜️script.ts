#!/usr/bin/env repo
import {runBlockerCommand} from "../../⌨️command/🟦️.ts";

/** 🚧️ `repo ./📜️script.ts report|confirm|triage|resolve|list|show [flags]`: the fleet blocker verbs for a machine whose installed `repo` predates `repo blocker`; same flags, answers and log as the Rust verbs, run from inside a checkout. @see ../../README.md */
process.stdout.on("error",()=>undefined);
process.exitCode=runBlockerCommand(process.argv.slice(2),{cwd:process.cwd(),environment:process.env,sinks:{out:text=>{process.stdout.write(text);},err:text=>{process.stderr.write(text);}}});
