#!/usr/bin/env python3
"""🚦️ Two refusals every editor shares, host only: a plugin's own refusal (`app.message`, a code ending `.unknown`) is no
longer INTERNAL, and a guest that trapped on `unreachable` says so with its function and callers instead of "no admitted
physical execution plan": python3 apply.py [--root <tree>] [--check] (default: the live tree; safe to run twice)."""
import os, sys

args = sys.argv[1:]
os.chdir(args[args.index('--root') + 1] if '--root' in args else '/Users/ueli/Documents/semio')
M = '🧰️framework/🛍️products/💻️os/🔨️modules/'
PORT = M + '🌉️mcp/🔀️dispatch/🔌️channel-port/🦀️.rs'
CASES = M + '🌉️mcp/🔀️dispatch/🔌️channel-port/guest-refusal-cases.json'
STEP = M + '🔌️plugin/🧠️interpreter/🏗️instance/▶️invocation/🦀️.rs'
FALLBACK = '        _ => GatewayError::new(GatewayErrorCode::Internal, fault.message.clone()),\n    }'
ARMS = '''        "app.message" => GatewayError::new(GatewayErrorCode::PreconditionFailed, fault.message.clone()).with_details(serde_json::json!({ "faultCode": fault.code })),
        code if code.ends_with(".unknown") => GatewayError::new(GatewayErrorCode::NotFound, fault.message.clone()).with_details(serde_json::json!({ "faultCode": fault.code })),
'''
ROW = '  {\n    "faultCode": "app.command.invalid-args",\n    "code": "INPUT_INVALID"\n  },\n'
ROWS = '  {\n    "faultCode": "app.message",\n    "code": "PRECONDITION_FAILED"\n  },\n  {\n    "faultCode": "drawing.example.unknown",\n    "code": "NOT_FOUND"\n  },\n'
NOPLAN = '_=>return Err(refused("Core instruction has no admitted original physical execution plan").into())};'
TRAP = '0x00=>return Err(ValueError::new(ValueRefusalKind::UnsupportedOwner,format!("the plugin trapped on unreachable (a panic, an abort or a failed allocation) in function {} before pc {pc}, called through {:?}",frame.function,machine.frames.iter().rev().skip(1).take(12).map(|frame|frame.function).collect::<Vec<_>>())).into()),'
EDITS = [(PORT, FALLBACK, ARMS + FALLBACK, '"app.message" =>'), (CASES, ROW, ROW + ROWS, '"app.message"'), (STEP, NOPLAN, TRAP + NOPLAN, 'trapped on unreachable')]
writes, problems = {}, []
for path, old, new, done in EDITS:
    text = open(path, encoding='utf-8').read()
    if done in text:
        continue
    if text.count(old) != 1:
        problems.append(f'{path}: {text.count(old)} matches of {old[:80]!r}')
        continue
    writes[path] = text.replace(old, new)
if problems:
    sys.exit('nothing written:\n' + '\n'.join(problems))
if '--check' in args:
    sys.exit('not applied: ' + ', '.join(writes) if writes else None)
for path, text in writes.items():
    open(path, 'w', encoding='utf-8').write(text)
    print('wrote', path)
print(len(writes), 'files written')
