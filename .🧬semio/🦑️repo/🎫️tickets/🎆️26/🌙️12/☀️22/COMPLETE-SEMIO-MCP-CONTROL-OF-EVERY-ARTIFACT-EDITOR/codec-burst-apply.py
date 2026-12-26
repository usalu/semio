#!/usr/bin/env python3
"""🚀️Codec operations run their instructions in bursts like actor turns (`step_bursting`), with its law: applies to the tree given by `--to <root>`
(default: the live tree); `--check` only verifies that every anchor holds."""
import pathlib, sys
root = pathlib.Path(sys.argv[sys.argv.index("--to") + 1] if "--to" in sys.argv else "/Users/ueli/Documents/semio")
M = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter"
made = pathlib.Path("/Users/ueli/Documents/semio/.cache/native-mcp/codec-src/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧠️interpreter")
writes = {}

def swap(name, anchor, replacement, done):
    text = writes.get(name) or (M / name).read_text()
    if done in text:
        return
    if text.count(anchor) != 1:
        sys.exit(f"anchor {text.count(anchor)} times in {name}: {anchor[:80]!r}")
    writes[name] = text.replace(anchor, replacement)

def block(name, start, end):
    text = (made / name).read_text()
    return text[text.index(start):text.index(end)]

boundary = "🔌️owned-semio-boundary/🦀️.rs"
step = "    pub fn step(&mut self, fuel: u64, control: StepControl) -> CoreStepOutcome {\n        self.core.step(fuel, control)\n    }\n"
lend = "\n    /// 🫱️ Lends the core instance to the executor that runs its instructions in bursts.\n    pub fn core_mut(&mut self) -> &mut CoreInstance {\n        &mut self.core\n    }\n"
swap(boundary, step, step + lend, "fn core_mut")
invocation = "🏗️instance/▶️invocation/🦀️.rs"
text = (made / invocation).read_text()
at = text.index("/// 🚀️ [`CoreInstance::step`] with the burst in front of it")
function = text[at:text.index("\n }\n}\n", at) + len("\n }\n}\n")]
swap(invocation, '#[path="🚀️burst/🦀️.rs"]\nmod burst;\n', '#[path="🚀️burst/🦀️.rs"]\nmod burst;\n' + function, "fn step_bursting")
swap("🏗️instance/🦀️.rs", "pub use original_invocation::{", "pub use original_invocation::{step_bursting,", "step_bursting,")
resume = "🏃️runtime/⏯️operation-begin-resume-and-cancel/🦀️.rs"
current = (M / resume).read_text()
if "step_bursting" not in current:
    tail = ".step(grant, StepControl::default()) {"
    if current.count(tail) != 1:
        sys.exit(f"anchor {current.count(tail)} times in {resume}")
    end = current.index(tail)
    begin = current.rfind("match state.actor.as_mut()", 0, end)
    actor = current[begin + len("match "):end]
    writes[resume] = current[:begin] + "match semio_plugin_interpreter_instance::step_bursting(" + actor + ".core_mut(), grant, StepControl::default()) {" + current[end + len(tail):]
law = "🏗️instance/▶️invocation/🧪️tests/🚀️burst/🦀️.rs"
current, new = (M / law).read_text(), (made / law).read_text()
if "fn step_bursting_matches_single_steps_exactly" not in current:
    writes[law] = current + "\n" + new[new.index("/// 🏁️ Runs function 0 of `bytes` to its end"):]
if "--check" not in sys.argv:
    for name, text in writes.items():
        (M / name).write_text(text)
print(f"{'anchors hold' if '--check' in sys.argv else 'applied'}: {len(writes)} files to change in {root}")
