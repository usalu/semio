"""🚚️ Moves inline `#[cfg(test)] mod name { … }` blocks of the crates named below into files of their own, with relative fixture paths adjusted. Run from the repo root; idempotent."""
import os, re

B = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
A = B + "🗃️document/🗄️document-archive-load/🦀️.rs"
V = B + "🗃️document/🧾️store-replacement-vocabulary/🦀️.rs"
I = B + "🗃️document/🧰️store-replacement-initializer-and-retirement/🦀️.rs"
S = B + "🖥️host/🚪️io/🪶️snapshot/🦀️.rs"
M = B + "🖥️host/🚪️io/🪶️snapshot/📨️metadata/🦀️.rs"
O = "🧰️framework/🔨️modules/📡️replication/🔗️causal/🔀️transition/🔁️fold/🏗️birth/🎟️original/🦀️.rs"
U = B + "📜️declaration/⏯️tool-run/🤝️actor-subscription/🦀️.rs"
C = B + "📜️declaration/🪆️child/🛬️lifted/👁️read/🦀️.rs"
R = B + "⚛️reactor/🔄️turn/"
MOVES = [
    ("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔄️sync/🖥️native/📥️lifted/🔄️sync/📖️archive-source.rs", "pair_source_tests", "👯️archive-pair-source", "👯️ An archive pair is read from its two source folders."),
    (R + "⌨️command-ingress-turn/🦀️.rs", "maintenance_wait_tests", "🧰️maintenance-wait", "🧰️ Commands that wait for maintenance."),
    (R + "⌨️command-ingress-turn/🦀️.rs", "liveness_tests", "💓️liveness", "💓️ A command turn always moves or says what it waits for."),
    (R + "🎯️dirty-poll-surfaces/🦀️.rs", "arena_starved_tests", "🏟️arena-starved", "🏟️ Dirty surfaces while the arena has no room."),
    (R + "📨️event-dispatch/🦀️.rs", "mounted_intent_origin_tests", "📌️mounted-intent-origin", "📌️ The origin of an intent on a mounted window."),
    (U, "tests", "🤝️actor-subscription", "🤝️ The subscription of a tool run to its actor."),
    (C, "shared_root_laws", "🌳️shared-root", "🌳️ Reads of a child share one root and release it once."),
    (O, "rejection_laws", "🚫️rejection", "🚫️ A rejected original fold birth returns every owner within its grants."),
    (A, "original_archive_admission_laws", "🎟️original-archive-admission", "🎟️ Admission of an original document archive: grants, refusals and complete retirement."),
    (A, "progress_laws", "📈️progress", "📈️ Completed work of an archive load never runs backwards."),
    (A, "stall_wait_laws", "⏳️stall-wait", "⏳️ A stalled archive load waits a bounded time."),
    (A, "fault_once_laws", "⚠️fault-once", "⚠️ A faulted archive load reports its fault exactly once."),
    (V, "stage_laws", "🪜️stages", "🪜️ The stages of a store replacement."),
    (V, "refusal_load_fault_laws", "🚫️refusal-load-fault", "🚫️ Every refusal of a store replacement becomes its own load fault."),
    (I, "worker_idle_laws", "💤️worker-idle", "💤️ An idle initializer worker is told apart from a dead one."),
    (S, "tests", "🪶️snapshot", "🪶️ The host snapshot reader and writer."),
    (M, "tests", "📨️metadata", "📨️ The metadata of a host snapshot."),
]
for path, module, folder, title in MOVES:
    text = open(path, encoding="utf8").read()
    match = re.search(r"^#\[cfg\(test\)\]\n((?:pub(?:\([^)]*\))? )?mod " + module + r") ?\{(.*?)^\}\n?", text, re.M | re.S)
    if not match:
        print("nothing to move:", module)
        continue
    lines = match.group(2).strip("\n").split("\n")
    pads = [len(line) - len(line.lstrip(" ")) for line in lines if line.strip()]
    pad = min(pads)
    raw = re.search(r'r#+"[^"]*\n', match.group(2))
    body = "\n".join(line if raw else line[pad:] for line in lines)
    body = re.sub(r'((?:include_str|include_bytes|include)!\(\s*")(?!/)', r"\1../../", body)
    body = re.sub(r'(#\[path\s*=\s*")', r"\1../../", body)
    target = f"{os.path.dirname(path)}/🧪️tests/{folder}/🦀️.rs"
    assert not os.path.exists(target), target
    assert len(target) < 220
    os.makedirs(os.path.dirname(target), exist_ok=True)
    open(target, "w", encoding="utf8").write(f"//! {title}\n\n{body}\n")
    mount = f'#[cfg(test)]\n#[path = "🧪️tests/{folder}/🦀️.rs"]\n{match.group(1)};\n'
    open(path, "w", encoding="utf8").write(text[:match.start()] + mount + text[match.end():])
    print("moved", module, len(body.encode()), "raw string kept" if raw else "")
    for include in re.findall(r'(?:include_str|include_bytes|include)!\(\s*"([^"]+)"', body):
        print("   include", include, os.path.exists(os.path.join(os.path.dirname(target), include)))
