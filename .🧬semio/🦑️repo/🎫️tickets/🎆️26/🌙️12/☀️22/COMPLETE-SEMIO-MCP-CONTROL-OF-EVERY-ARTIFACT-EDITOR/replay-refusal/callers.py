#!/usr/bin/env python3
"""🔁️ The other owners that transfer a ready frame in a later call re-bind it first, like the replay's post custody (needs
apply.py): callers.py --root <tree> [--check]."""
import pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index('--root') + 1])
check = '--check' in sys.argv
F = root / '🧰️framework'
STORE = F / '🛍️products/💻️os/🔨️modules/🏪️store'
planned, problems = {}, []


def replace(path, old, new, marker):
    text = planned.get(path, path.read_text())
    if marker in text:
        return
    if text.count(old) != 1:
        problems.append(f'{path.relative_to(root)}: expected one match, found {text.count(old)}: {old[:90]!r}')
        return
    planned[path] = text.replace(old, new)


replace(STORE / '📬️paged-one-item/🧬️mutation-apply/commit-post.rs', '                drop(raw.transfer_into(&mut value, effect,', '                raw.rebind_ready_to_turn(effect);\n                drop(raw.transfer_into(&mut value, effect,', 'raw.rebind_ready_to_turn(effect);')
replace(STORE / '⚙️engine/🗄️stage/📥️lifted/🗄️durable-group/🧵️binding/🦀️.rs', 'drop(effect.transfer_into(outcome,loan,', 'effect.rebind_ready_to_turn(loan);drop(effect.transfer_into(outcome,loan,', 'effect.rebind_ready_to_turn(loan);')
replace(F / '🔨️modules/🌱️value/🛬️decode/🏭️construction/🧳️slots/🦀️.rs', 'return Ok(reply.complete(Err(invalid().into())))}self.effect.transfer_into(output,effect,reply)', 'return Ok(reply.complete(Err(invalid().into())))}self.effect.rebind_ready_to_turn(effect);self.effect.transfer_into(output,effect,reply)', 'self.effect.rebind_ready_to_turn(effect);')
if problems:
    sys.exit('\n'.join(problems))
for path, text in planned.items():
    print(('would change ' if check else 'changed ') + str(path.relative_to(root)))
    if not check:
        path.write_text(text)
if not planned:
    print('already applied')
