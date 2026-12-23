"""🧩️ Prints the control-flow and call skeleton of stripped wasm functions. Usage: python3 <this file> <core.wasm> <function index>..."""
import sys, runpy, io, contextlib
path = sys.argv[1]
indices = [int(a) for a in sys.argv[2:]]
sys.argv = [sys.argv[0], path]
with contextlib.redirect_stdout(io.StringIO()):
    located = runpy.run_path(__file__.replace("wasm-shape", "wasm-locate"))
b, bodies, imported, leb = located["b"], located["bodies"], located["imported"], located["leb"]

def skeleton(index):
    k, end = bodies[index - imported]
    count, k = leb(b, k)
    for _ in range(count):
        _, k = leb(b, k); k += 1
    depth = 0
    while k < end:
        at, op = k, b[k]; k += 1
        def out(text): print(f"{at:>10} {'  ' * min(depth, 30)}{text}")
        if op in (2, 3, 4):
            if b[k] == 0x40 or b[k] >= 0x6f and b[k] <= 0x7f: k += 1
            else: _, k = leb(b, k, True)
            out({2: "block", 3: "LOOP", 4: "if"}[op]); depth += 1
        elif op == 5: out("else")
        elif op == 11: depth -= 1; out("end")
        elif op in (12, 13): label, k = leb(b, k); out(f"{'br' if op == 12 else 'br_if'} {label}")
        elif op == 14:
            n, k = leb(b, k); labels = []
            for _ in range(n + 1): label, k = leb(b, k); labels.append(label)
            out(f"br_table {labels}")
        elif op == 15: out("return")
        elif op == 0: out("unreachable")
        elif op == 0x10: callee, k = leb(b, k); out(f"call {callee}")
        elif op == 0x11: _, k = leb(b, k); _, k = leb(b, k); out("call_indirect")
        elif op in (0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0xd2): _, k = leb(b, k)
        elif op == 0x1c: n, k = leb(b, k); k += n
        elif 0x28 <= op <= 0x3e: flags, k = leb(b, k); _, k = leb(b, k)
        elif op in (0x3f, 0x40): k += 1
        elif op in (0x41, 0x42): _, k = leb(b, k, True)
        elif op == 0x43: k += 4
        elif op == 0x44: k += 8
        elif op == 0xd0: k += 1
        elif op == 0xfc:
            sub, k = leb(b, k)
            for _ in range({8: 2, 9: 1, 10: 2, 11: 1, 12: 2, 13: 1, 14: 2, 15: 1, 16: 1, 17: 1}.get(sub, 0)): _, k = leb(b, k)

for index in indices:
    print(f"== function {index}")
    skeleton(index)
