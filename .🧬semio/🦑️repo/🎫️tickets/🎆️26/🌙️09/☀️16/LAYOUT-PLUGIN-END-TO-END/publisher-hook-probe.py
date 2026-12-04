import json, pathlib, re, subprocess
root = pathlib.Path.cwd()
source = (root / '🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️testkit/🦀️.rs').read_text()
fixture = json.loads((root / '🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️testkit/🧪️tests/publisher.json').read_text())
thread = next(line.strip() for line in source.splitlines() if 'thread_local!' in line)
names = ['set_birth_receipt_refusal', 'set_publisher_birth_receipt_refusal', 'arm_publisher_birth_receipt_refusal']
functions = [next(line.strip() for line in source.splitlines() if f'fn {name}(' in line) for name in names]
test = []
for row in fixture:
    b = lambda key: str(row[key]).lower()
    test += [f'set_birth_receipt_refusal({b("general")});set_publisher_birth_receipt_refusal({b("request")});arm_publisher_birth_receipt_refusal();assert_eq!(NEXT_BIRTH_REFUSAL.with(|f|f.get()),{b("afterFirst")});NEXT_BIRTH_REFUSAL.with(|f|f.set({b("general")}));arm_publisher_birth_receipt_refusal();assert_eq!(NEXT_BIRTH_REFUSAL.with(|f|f.get()),{b("afterSecond")});']
code = thread + '\n' + '\n'.join(functions) + '\nfn main(){' + ''.join(test) + '}'
rustc = root / '.cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
output = root / '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/LAYOUT-PLUGIN-END-TO-END/🗑️generated/publisher-hook-probe'
subprocess.run([str(rustc), '-', '-o', str(output)], input=code, text=True, check=True)
subprocess.run([str(output)], check=True)
print('Rust extracted implementation: all fixture cases passed')
