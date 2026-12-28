"""🧮️ Applies every prepared draw edit in memory, in the planned order, and reports what does not fit. Writes nothing.

Run: python3 -I -B check-all-plans.py [--all] [--only <part of a source name>] [--dump <relative path>] [--all-references] [--state]
An audit hook refuses every write, rename, delete and process start, also from the prepared scripts it executes.
"""
import builtins, difflib, hashlib, io, json, os, pathlib, posixpath, re, shutil, sys, traceback

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.abspath(os.path.join(HERE, *[".."] * 7))
D = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing"
S = D + "/🏅️standards/🔖️1/🪆️subsets/✳️any"
E = S + "/✏️editor"
OS = "🧰️framework/🛍️products/💻️os/🔨️modules"
CP = D + "/✏️editor/🪆️1-any/🎮️commands/🖱️canvas-pointer-down"
WINDOW = E + "/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs"
ALIASES = {"D": D, "S": S, "E": E, "CP": CP, "G": S + "/🧬️schema/🧮️geometry", "SC": S + "/🧬️schema/🎬️scene", "H": D + "/🔨️modules/🏠️host/🧰️owned"}
TOOLS = {"W": WINDOW, "M": E + "/🛂️manifest/🦀️.rs", "Se": CP + "/🖌️drawing-session/🦀️.rs", "P": E + "/🎮️commands/🎛️edit-selection/🎚️panel/🦀️.rs"}
MAIN, PATHS, COLOUR = "main session", "draw-paths-tools", "draw-colour-export-view"
SOURCES = [
    ("limit-refusal", "Draw: limits", "list", "limit-refusal", None),
    ("trap-close-demand", MAIN, "list", "trap-close-demand", None),
    ("trap-close-demand-2", MAIN, "list", "trap-close-demand-2", None),
    ("native-holds-once", MAIN, "list", "native-holds-once", None),
    ("stuck-admission-phase", MAIN, "list", "stuck-admission-phase", None),
    ("lost-gesture-law", MAIN, "list", "lost-gesture-law", None),
    ("load-with-live-operations-law", MAIN, "list", "load-with-live-operations-law", None),
    ("merge-with-gesture-law", MAIN, "list", "merge-with-gesture-law", None),
    ("load-then-view-command-law", MAIN, "list", "load-then-view-command-law", None),
    ("check-in-load-law", MAIN, "list", "check-in-load-law", None),
    ("check-in-law-admission", MAIN, "list", "check-in-law-admission", None),
    ("never-opened-golden", MAIN, "list", "never-opened-golden", None),
    ("huge-fuel-load-law", MAIN, "list", "huge-fuel-load-law", None),
    ("hydration-retirement-diagnostic", MAIN, "list", "hydration-retirement-diagnostic", None),
    ("load-ends-live-operations", MAIN, "list", "load-ends-live-operations", None),
    ("load-ends-writes-law", MAIN, "list", "load-ends-writes-law", None),
    ("admission-stall-ends", MAIN, "list", "admission-stall-ends", None),
    ("retained-advance-diagnostic", MAIN, "list", "retained-advance-diagnostic", None),
    ("guest-turn-fuel-ceiling", MAIN, "list", "guest-turn-fuel-ceiling", None),
    ("press-waits-and-asks-again-law", MAIN, "list", "press-waits-and-asks-again-law", None),
    ("press-waits-and-asks-again", MAIN, "list", "press-waits-and-asks-again", None),
    ("lone-group-becomes-root", MAIN, "list", "lone-group-becomes-root", None),
    ("held-arrow-key", MAIN, "list", "held-arrow-key", None),
    ("inspector-live-effects", MAIN, "list", "inspector-live-effects", None),
    ("inspector-live-paint", MAIN, "list", "inspector-live-paint", None),
    ("changed-nothing-core", MAIN, "list", "changed-nothing-core", None),
    ("park-waiting-operations", MAIN, "list", "park-waiting-operations", None),
    ("frame-select-with-select", MAIN, "list", "frame-select-with-select", None),
    ("lasso-takes-inside", MAIN, "list", "lasso-takes-inside", None),
    ("double-click-edit-nodes", MAIN, "list", "double-click-edit-nodes", None),
    ("lasso-lane-keeps-path", MAIN, "list", "lasso-lane-keeps-path", None),
    ("editing-keys-under-every-tool", MAIN, "list", "editing-keys-under-every-tool", None),
    ("unmounted-feature-laws", MAIN, "list", "unmounted-feature-laws", None),
    ("import-takes-its-files", MAIN, "list", "import-takes-its-files", None),
    ("boolean-tool-goes", MAIN, "list", "boolean-tool-goes", None),
    ("boolean-tool-guard", MAIN, "list", "boolean-tool-guard", None),
    ("context-menu-combine", MAIN, "list", "context-menu-combine", None),
    ("grab-marquee-borrow", MAIN, "list", "grab-marquee-borrow", None),
    ("made-is-selected", MAIN, "list", "made-is-selected", None),
    ("escape-keeps-the-draft", MAIN, "list", "escape-keeps-the-draft", None),
    ("night-law-cures", MAIN, "list", "night-law-cures", None),
    ("full-cache-keeps-the-picture", MAIN, "list", "full-cache-keeps-the-picture", None),
    ("thick-line-module", MAIN, "list", "thick-line-module", None),
    ("centre-line-data", MAIN, "list", "centre-line-data", None),
    ("centre-line-point", MAIN, "list", "centre-line-point", None),
    ("centre-line-frame", MAIN, "list", "centre-line-frame", None),
    ("centre-line-lasso", MAIN, "list", "centre-line-lasso", None),
    ("centre-line-placement", MAIN, "list", "centre-line-placement", None),
    ("centre-line-switch", MAIN, "list", "centre-line-switch", None),
    ("press-unanswered-notice", MAIN, "list", "press-unanswered-notice", None),
    ("long-pencil-strokes-keep-the-document-law", MAIN, "list", "long-pencil-strokes-keep-the-document-law", None),
    ("refused-geometry-stays-with-its-object", MAIN, "list", "refused-geometry-stays-with-its-object", None),
    ("stroke-hit-without-outline-job", MAIN, "list", "stroke-hit-without-outline-job", None),
    ("stroke-hit-under-transforms-law", MAIN, "list", "stroke-hit-under-transforms-law", None),
    ("stroke-region-reference-rows", MAIN, "list", "stroke-region-reference-rows", None),
    ("raster-export-refuses-long-stroke-law", MAIN, "list", "raster-export-refuses-long-stroke-law", None),
    ("raster-export-refuses-long-stroke", MAIN, "list", "raster-export-refuses-long-stroke", None),
    ("input-beside-commit-law", MAIN, "list", "input-beside-commit-law", None),
    ("hover-never-holds-the-queue-law", MAIN, "list", "hover-never-holds-the-queue-law", None),
    ("input-beside-commit-owner-law", MAIN, "list", "input-beside-commit-owner-law", None),
    ("input-beside-commit", MAIN, "list", "input-beside-commit", None),
    ("pencil-strokes-keep-memory-flat-law", MAIN, "list", "pencil-strokes-keep-memory-flat-law", None),
    ("shell-effect-shows-notice", MAIN, "list", "shell-effect-shows-notice", None),
    ("worker-fault-shows-cause", MAIN, "list", "worker-fault-shows-cause", None),
    ("stroke-region-without-union", MAIN, "list", "stroke-region-without-union", None),
    ("press-after-pencil-stroke-law", MAIN, "list", "press-after-pencil-stroke-law", None),
    ("producer-retire-stays-retiring", MAIN, "list", "producer-retire-stays-retiring", None),
    ("load-refuses-queued-writes-law", MAIN, "list", "load-refuses-queued-writes-law", None),
    ("load-refuses-queued-writes", MAIN, "list", "load-refuses-queued-writes", None),
    ("turn-slice-ceiling-law", MAIN, "list", "turn-slice-ceiling-law", None),
    ("turn-slice-ceiling", MAIN, "list", "turn-slice-ceiling", None),
    ("huge-fuel-load-law-running-clock", MAIN, "list", "huge-fuel-load-law-running-clock", None),
    ("hydration-batch-ends-without-progress", MAIN, "list", "hydration-batch-ends-without-progress", None),
    ("fuel-not-truncated-on-32-bit", MAIN, "list", "fuel-not-truncated-on-32-bit", None),
    ("press-after-fill-edit-law", MAIN, "list", "press-after-fill-edit-law", None),
    ("worker-pass-page-renewal", MAIN, "list", "worker-pass-page-renewal", None),
    ("worker-idle-bound", MAIN, "list", "worker-idle-bound", None),
    ("worker-idle-bound-law", MAIN, "list", "worker-idle-bound-law", None),
    ("history-room", MAIN, "plan", "🧱️plan-history-room.md", {}),
    ("history-room-gaps", MAIN, "list", "history-room-gaps", None),
    ("history-room-open", MAIN, "list", "history-room-open", None),
    ("split-crates", MAIN, "script", "split-draw-crates.py", ["apply"]),
    ("explicit-mutation-arms", MAIN, "list", "explicit-mutation-arms", None),
    ("test-targets", MAIN, "script", "🧪️apply-test-target-edits.py", []),
    ("german-spelling", MAIN, "script", "apply-german-spelling.py", []),
    ("multi-user", MAIN, "script", "🧩️prepared-copies/apply-multi-user.py", ["apply"]),
    ("history-room-units", MAIN, "list", "history-room-units", None),
    ("prepared-copies", MAIN, "script", "🧩️prepared-copies/apply.py", ["apply"]),
    ("one-copy", MAIN, "script", "🧩️prepared-copies/apply-one-copy.py", ["apply"]),
    ("layer-depth", MAIN, "script", "🧩️prepared-copies/apply-depth.py", ["apply"]),
    ("layer-index", MAIN, "script", "🧩️prepared-copies/apply-index.py", ["apply"]),
    ("shared-rows", MAIN, "script", "🧩️prepared-copies/apply-shared.py", ["apply"]),
    ("banded-filter", MAIN, "script", "🎞️banded-painter/🐍️edits.py", ["filter", "--apply"]),
    ("geometry-tools", MAIN, "plan", "📦️plan-geometry-tools.md", {}),
    ("select-same", MAIN, "list", "select-same", None),
    ("anchor-align", MAIN, "list", "anchor-align", None),
    ("measure", MAIN, "list", "measure", None),
    ("regions", PATHS, "plan", "🧵️plan-regions.md", {}),
    ("regions-command-laws", MAIN, "list", "regions-command-laws", None),
    ("round-corners", MAIN, "list", "round-corners", None),
    ("tools", PATHS, "plan", "🧵️plan-tools.md", TOOLS),
    ("outlines", PATHS, "plan", "🧵️plan-outlines.md", {}),
    ("colour-modules", COLOUR, "list", "colour-modules", None),
    ("raster-encoders", COLOUR, "list", "raster-encoders", None),
    ("pixels-split", COLOUR, "list", "pixels-split", None),
    ("eps-export", COLOUR, "list", "eps-export", None),
    ("export-route", COLOUR, "list", "export-route", None),
    ("banded-bands", MAIN, "script", "🎞️banded-painter/🐍️edits.py", ["bands", "rolling", "--apply"]),
    ("export-losses", COLOUR, "list", "export-losses", None),
    ("dxf-astral-characters", MAIN, "list", "dxf-astral-characters", None),
    ("playground-check", MAIN, "list", "playground-check", None),
    ("language-switch", MAIN, "list", "language-switch", None),
    ("picture-names", COLOUR, "list", "picture-names", None),
    ("pdf-import", COLOUR, "list", "pdf-import", None),
    ("colour-interface", COLOUR, "list", "colour-interface", None),
    ("view-mounts", COLOUR, "list", "view-mounts", None),
    ("view-features", COLOUR, "list", "view-features", None),
    ("job-progress", PATHS, "plan", "🧵️plan-job-progress.md", {}),
    ("document-switch", PATHS, "plan", "🧵️plan-job-progress.md", {}),
    ("commit-hold", "OS shell: document switch", "list", "commit-hold", None),
    ("cover-focus", "OS shell: document switch", "list", "cover-focus", None),
    ("export-owner", "OS shell: document switch", "list", "export-owner", None),
    ("command-opening", "OS shell: document switch", "list", "command-opening", None),
    ("import-kept", "OS shell: document switch", "list", "import-kept", None),
    ("type-ahead-keys", "OS shell: document switch", "list", "type-ahead-keys", None),
    ("edit-bytes-limit", "OS shell: document switch", "list", "edit-bytes-limit", None),
    ("lost-gesture", "OS shell: document switch", "list", "lost-gesture", None),
    ("freehand-tools-stay", "draw: freehand tools stay active", "list", "freehand-tools-stay", None),
    ("tool-choice", "OS shell: document switch", "list", "tool-choice", None),
    ("step-a-traits", COLOUR, "list", "rebase-step-a", ["R1", "R2", "R3", "R7", "R4", "R5", "R6", "R8", "R9", "R10"]),
    ("batch-files", COLOUR, "list", "batch-files", None),
    ("step-a-freshness", COLOUR, "list", "rebase-step-a", ["R11"]),
    ("notices-5-9", COLOUR, "list", "export-notices", ["7."]),
    ("step-a-rest", COLOUR, "list", "rebase-step-a", ["R12", "R13"]),
    ("photo-reduce", MAIN, "list", "photo-reduce", None),
    # withdrawn 2026-12-24 (🖼️pictures-after-release.md): publication-path; 🧾️edits/publication-path.json is kept.
    # withdrawn 2026-12-24 (🖼️pictures-after-release.md): dead-code; 🧾️edits/dead-code.json is kept.
    # withdrawn 2026-12-24 (🖼️pictures-after-release.md): asset-rules; 🧾️edits/asset-rules.json is kept.
    # withdrawn 2026-12-24 (🧭️third-build.md §3): orientation is not needed, the picture module applies EXIF itself; 🧾️edits/orientation.json is kept.
    # withdrawn 2026-12-24 (🖼️pictures-after-release.md): stream-mount; 🧾️edits/stream-mount.json is kept.
    ("picture-metadata", MAIN, "list", "picture-metadata", None),
    ("picture-shell-readers", MAIN, "list", "picture-shell-readers", None),
    # withdrawn 2026-12-24 (🖼️pictures-after-release.md): picture-clean-paths; 🧾️edits/picture-clean-paths.json is kept.
    ("pdf-import-port", COLOUR, "list", "pdf-import-port", None),
    ("picture-rows", MAIN, "list", "picture-rows", None),
    ("blob-reference-type", MAIN, "list", "blob-reference-type", None),
    ("picture-original", MAIN, "list", "picture-original", None),
    ("blob-hub-checks", MAIN, "list", "blob-hub-checks", None),
    ("blob-byte-transfer", MAIN, "list", "blob-byte-transfer", None),
    ("byte-tree-port", MAIN, "list", "byte-tree-port", None),
    ("multi-user-after-step-a", MAIN, "script", "🧩️prepared-copies/apply-multi-user.py", ["apply", "gestures"]),
    ("fonts-phase-b", MAIN, "list", "fonts-phase-b", None),
    ("fonts-shaper", MAIN, "list", "fonts-shaper", None),
    ("fonts-layout", MAIN, "list", "fonts-layout", None),
    ("fonts-fallback", MAIN, "list", "fonts-fallback", None),
    ("import-image-refusals", MAIN, "list", "import-image-refusals", None),
    ("text-weight", MAIN, "list", "text-weight", None),
    ("text-weight-face-notice", MAIN, "list", "text-weight-face-notice", None),
    ("shipped-roots", MAIN, "list", "shipped-roots", None),
    ("fonts-cjk", MAIN, "list", "fonts-cjk", None),
    ("fonts-alternates", MAIN, "list", "fonts-alternates", None),
    ("fonts-oracle-tests", MAIN, "list", "fonts-oracle-tests", None),
    ("list-operations", MAIN, "script", "🧩️prepared-copies/apply-list-operations.py", ["apply"]),
    ("multi-user-wide", MAIN, "script", "🧩️prepared-copies/apply-multi-user.py", ["apply", "limits", "wide"]),
    ("picture-bytes-core", MAIN, "list", "picture-bytes-core", None),
    ("picture-bytes-producers", MAIN, "list", "picture-bytes-producers", None),
    ("picture-bytes-rows", MAIN, "list", "picture-bytes-rows", None),
    ("paged-imports", MAIN, "list", "paged-imports", None),
    ("unrun-draw-tests", MAIN, "list", "unrun-draw-tests", None),
    ("history-index", MAIN, "list", "history-index", None),
    ("history-capacity", MAIN, "list", "history-capacity", None),
    ("unknown-window-refused", MAIN, "list", "unknown-window-refused", None),
    ("history-edit-op-limit", MAIN, "list", "history-edit-op-limit", None),
    ("history-edit-op-laws", MAIN, "list", "history-edit-op-laws", None),
    ("json-import-law", MAIN, "list", "json-import-law", None),
    ("bulk-copy-law", MAIN, "list", "bulk-copy-law", None),
    ("bulk-refusal-law", MAIN, "list", "bulk-refusal-law", None),
    ("image-import-loan", MAIN, "list", "image-import-loan", None),
    ("picture-sweep-law", MAIN, "list", "picture-sweep-law", None),
    ("picture-reopen", MAIN, "list", "picture-reopen", None),
    ("lane-bounded-bypass", MAIN, "list", "lane-bounded-bypass", None),
    ("lane-bounded-bypass-rust", MAIN, "list", "lane-bounded-bypass-rust", None),
    ("maintenance-unit-repeat", MAIN, "list", "maintenance-unit-repeat", None),
    ("draw-shell-occupancy", MAIN, "list", "draw-shell-occupancy", None),
    ("maintenance-walk-cost", MAIN, "list", "maintenance-walk-cost", None),
    ("press-counters", MAIN, "list", "press-counters", None),
    ("restore-lost-effects", MAIN, "list", "restore-lost-effects", None),
    ("restore-lost-effects-media", MAIN, "list", "restore-lost-effects-media", None),
    ("maintenance-stage-count", MAIN, "list", "maintenance-stage-count", None),
    ("undo-waits-for-release", MAIN, "list", "undo-waits-for-release", None),
    ("painted-edge-law", MAIN, "list", "painted-edge-law", None),
    ("maintenance-walk-rest", MAIN, "list", "maintenance-walk-rest", None),
    ("fuel-overspend-probe", MAIN, "list", "fuel-overspend-probe", None),
    ("draw-editor-test-split", MAIN, "list", "draw-editor-test-split", None),
    ("guides", MAIN, "list", "guides", None),
    ("pdf-one-reader", COLOUR, "list", "pdf-one-reader", None),
    ("layer-buttons", MAIN, "list", "layer-buttons", None),
    ("new-drawing", MAIN, "list", "new-drawing", None),
    ("fonts-on-demand", "Draw: text", "list", "fonts-on-demand", None),
    ("changed-row-work", "Draw: limits", "list", "changed-row-work", None),
    ("large-a-1-paged-tables", "Draw: limits", "list", "large-a-1-paged-tables", None),
    ("large-a-2-sliced-keys", "Draw: limits", "list", "large-a-2-sliced-keys", None),
    ("layer-view", "Draw: limits", "list", "layer-view", None),
    ("shared-list-defaults", "Draw: limits", "list", "shared-list-defaults", None),
    ("browser-store-lane", "Draw: browser store", "list", "browser-store-lane", None),
    ("browser-store-library", "Draw: browser store", "list", "browser-store-library", None),
    ("browser-store-durability", "Draw: browser store", "list", "browser-store-durability", None),
    ("browser-store-topbar", MAIN, "list", "browser-store-topbar", None),
    ("browser-store-session", "Draw: browser store", "list", "browser-store-session", None),
    ("document-switch-shell", "OS shell: document switch", "list", "document-switch", None),
    ("document-switch-turns", "OS shell: document switch", "list", "document-switch-turns", None),
    ("commit-order", "OS shell: document switch", "list", "commit-order", None),
    ("crossing-log", "OS shell: document switch", "list", "crossing-log", None),
    ("command-wake", "OS shell: document switch", "list", "command-wake", None),
    ("browser-store-fixes", "Draw: browser store", "list", "browser-store-fixes", None),
    ("empty-birth", "Draw: browser store", "list", "empty-birth", None),
    ("storage-blocked", "Draw: browser store", "list", "storage-blocked", None),
    ("history-head-save", "Draw: browser store", "list", "history-head-save", None),
    ("archive-load-pace", "Draw: browser store", "list", "archive-load-pace", None),
    ("save-without-read-back", "Draw: browser store", "list", "save-without-read-back", None),
    ("append-save", "Draw: browser store", "list", "append-save", None),
    ("fresh-history", "Draw: browser store", "list", "fresh-history", None),
    ("history-bench", "Draw: browser store", "list", "history-bench", None),
    ("folded-golden", "Draw: browser store", "list", "folded-golden", None),
    ("takeover-retire", "Draw: browser store", "list", "takeover-retire", None),
    ("takeover-quiet", "Draw: browser store", "list", "takeover-quiet", None),
    ("after-picture-fixes", MAIN, "list", "after-picture-fixes", None),
    ("trap-encoder", MAIN, "list", "trap-encoder", None),
    ("trap-encoder-size", MAIN, "list", "trap-encoder-size", None),
    ("refusal-phases", MAIN, "list", "refusal-phases", None),
    ("refusal-shell", MAIN, "list", "refusal-shell", None),
    ("refusal-map-order", MAIN, "list", "refusal-map-order", None),
    ("refusal-jobs", MAIN, "list", "refusal-jobs", None),
    ("format-steps", MAIN, "list", "format-steps", None),
    ("undo-truth", MAIN, "list", "undo-truth", None),
    ("select-on-v", MAIN, "list", "select-on-v", None),
    ("labels-export-defaults", MAIN, "list", "labels-export-defaults", None),
    ("labels-section-titles", MAIN, "list", "labels-section-titles", None),
    ("inspector-one-geometry", MAIN, "list", "inspector-one-geometry", None),
    ("shell-detached-words", MAIN, "list", "shell-detached-words", None),
    ("draw-tools-ungrouped", MAIN, "list", "draw-tools-ungrouped", None),
    ("number-field-rounding", MAIN, "list", "number-field-rounding", None),
    ("utility-group-labels", MAIN, "list", "utility-group-labels", None),
    ("picture-bytes-typescript", MAIN, "list", "picture-bytes-typescript", None),
    ("picture-bytes-fixtures", MAIN, "list", "picture-bytes-fixtures", None),
    ("picture-bytes-readers", MAIN, "list", "picture-bytes-readers", None),
    ("picture-bytes-port", MAIN, "list", "picture-bytes-port", None),
    ("picture-bytes-one-cache", MAIN, "list", "picture-bytes-one-cache", None),
    ("picture-bytes-flate", MAIN, "list", "picture-bytes-flate", None),
    ("draw-refusal-notices", MAIN, "list", "draw-refusal-notices", None),
    ("text-path-bounds", MAIN, "list", "text-path-bounds", None),
    ("svg-path-steps", MAIN, "list", "svg-path-steps", None),
    ("picture-bytes-notices", MAIN, "list", "picture-bytes-notices", None),
    ("picture-bytes-sqlite-tables", MAIN, "list", "picture-bytes-sqlite-tables", None),
    ("text-weight-sqlite-columns", MAIN, "list", "text-weight-sqlite-columns", None),
    ("raster-export-spans", MAIN, "list", "raster-export-spans", None),
    ("quantum-export-pdf", MAIN, "list", "quantum-export-pdf", None),
    ("trace-luma-span", MAIN, "list", "trace-luma-span", None),
    ("gradient-fits-layer", MAIN, "list", "gradient-fits-layer", None),
    ("gradient-fits-stroke", MAIN, "list", "gradient-fits-stroke", None),
    ("boolean-skips-empty", MAIN, "list", "boolean-skips-empty", None),
    ("double-click-nodes", MAIN, "list", "double-click-nodes", None),
    ("gesture-new-press", MAIN, "list", "gesture-new-press", None),
    ("flat-shape-drag", MAIN, "list", "flat-shape-drag", None),
    ("group-selects-group", MAIN, "list", "group-selects-group", None),
]
OWNERS = {name: owner for name, owner, *_ in SOURCES}
LATER = re.compile(r"^## (Later|D3\b|3\. Live corners|4\. Width profile|7\. After batch)")
STOP = {"regions": re.compile(r"^## (Later|D3\b|E\. )"), "outlines": re.compile(r"^## (Later|3\. |4\. |7\. )"), "job-progress": re.compile(r"^#+ (Tests|Unproven|Part [23])"), "document-switch": re.compile(r"^#+ Part 4")}
START = {"document-switch": re.compile(r"^#+ Part 3")}
FILE = re.compile(r"`([^`\n]*/[^`\n]*\.(?:rs|tsx?|json|toml|graphql|proto|sql|semio|ebnf|g4|mjs))`")
FENCE = re.compile(r"^(`{3,})")
WRITES = {"os.mkdir", "os.rename", "os.remove", "os.rmdir", "os.link", "os.symlink", "os.truncate", "os.chmod", "os.system", "subprocess.Popen", "os.exec", "os.posix_spawn", "shutil.copyfile", "shutil.move", "shutil.rmtree"}

RAW = re.compile(r'b?r(#*)"')
CHARACTER = re.compile(r"'(?:\\(?:u\{[^}]*\}|x[0-9a-fA-F]{2}|.)|[^\\'\n])'")
REGEX = re.compile(r"/(?![*/ ])(?:\\.|\[(?:\\.|[^\]\\\n])*\]|[^/\\\n\[])+/[a-z]*")
RUST_ITEM = re.compile(r"\s*(?:pub(?:\([^)]*\))?\s+)?(?:default\s+)?(?:async\s+|unsafe\s+|extern\s+|const\s+(?=fn|unsafe|async))*(fn|struct|enum|union|trait|type|const|static|mod)\s+(?:mut\s+)?(?:r#)?([A-Za-z]\w*)")
overlay, new_files, moved = {}, {}, []
deleted, doomed = {}, []
SEARCHED = (".rs", ".ts", ".tsx", ".mts", ".cts", ".js", ".mjs", ".cjs", ".json", ".toml")
UNSEARCHED = {"node_modules", "target", "dist", "units", "🎫️tickets", "🗑️generated", "__pycache__"}
DATA = 4_000_000
COMMON = {"🦀️", "🟦️", "🔣️", "📐️", "mod", "index", "lib", "🧪️tests", "🧫️fixtures", "🧬️schema", "🔬️unit"}
SCRIPTS = ("📜️script.ts", "package.json", "project.json")
NEARBY = (".rs", ".ts", ".tsx", ".mts", ".cts", ".js", ".mjs", ".cjs", "/Cargo.toml", "/package.json", "/project.json")
QUOTED = r'''"(?:\\.|[^"\\\n])*"'''
TOKEN = {
    "rs": re.compile(r"//[^\n]*|/\*[\s\S]*?\*/|#\[\s*path\s*=\s*(?P<path>" + QUOTED + r")\s*\]|\bmod\s+(?:r#)?(?P<mod>\w+)\s*(?P<open>[;{])|(?P<text>" + QUOTED + r")|'(?:\\.|[^'\\\n])'|[{}]"),
    "": re.compile(r"(?m)^\s*//[^\n]*|/\*[\s\S]*?\*/|(?<![:\\])//[^\n\"'`]*$|(?P<text>" + QUOTED + r"|'(?:\\.|[^'\\\n])*'|`[^`\n$]*`)"),
}
real_open = io.open


def guard(event, args):
    if event == "open":
        mode, flags = args[1], args[2]
        if (isinstance(mode, str) and set(mode) & set("wax+")) or (isinstance(flags, int) and flags & (os.O_WRONLY | os.O_RDWR | os.O_CREAT | os.O_TRUNC)):
            raise PermissionError("check-all-plans writes nothing: " + str(args[0]))
    elif event in WRITES:
        raise PermissionError("check-all-plans refuses " + event)


def key(path):
    path = os.path.abspath(os.fspath(path))
    return os.path.relpath(path, ROOT) if path.startswith(ROOT + os.sep) else None


def original(rel):
    try:
        with real_open(os.path.join(ROOT, rel), encoding="utf-8", newline="") as handle:
            return handle.read()
    except (FileNotFoundError, IsADirectoryError, NotADirectoryError):
        return None


def base(rel):
    """The file as it is in the tree, or where a prepared move takes it from."""
    found = original(rel)
    for source, target in moved if found is None else []:
        if rel == target or rel.startswith(target + "/"):
            found = original(source + rel[len(target):])
            if found is not None:
                break
    return found


def text(rel):
    return None if rel in deleted else overlay[rel] if rel in overlay else base(rel)


def exists(rel):
    return rel in new_files or text(rel) is not None


def digest(rel):
    """SHA-256 of the file's bytes in the tree, or where a prepared move takes them from."""
    if any(rel == source or rel.startswith(source + "/") for source, _ in moved):
        return None
    for path in [rel] + [source + rel[len(target):] for source, target in moved if rel == target or rel.startswith(target + "/")]:
        try:
            with real_open(os.path.join(ROOT, path), "rb") as handle:
                return hashlib.sha256(handle.read()).hexdigest()
        except (FileNotFoundError, IsADirectoryError, NotADirectoryError):
            continue
    return None


def delete(name, entries):
    """Takes the files of one list's `deletes` out of the overlay; answers those that do not fit."""
    missed = []
    for entry in entries:
        rel, read = entry["path"], entry.get("sha256")
        found = digest(rel)
        if rel in deleted:
            missed.append((name, rel, "already deleted by " + deleted[rel]))
        elif found is None:
            missed.append((name, rel, "no such file"))
        elif found != read:
            missed.append((name, rel, f"changed since it was read: sha256 is {found}, the list has {read}"))
        else:
            deleted[rel] = name
            overlay.pop(rel, None)
            new_files.pop(rel, None)
    return missed


def scope(rel):
    """The plugin, else the framework module or top folder, that holds `rel`."""
    parts = rel.split("/")
    held = [at for at, part in enumerate(parts) if part == "🔌️plugins"][:1] or [at for at, part in enumerate(parts) if part in ("🔨️modules", "🛍️products")][-1:]
    return "/".join(parts[:min(held[0] + 2, len(parts) - 1) if held else 1])


def tree(tops, kinds):
    """(path after the prepared moves, path on disk) of every file below `tops` that may refer to another."""
    for top in sorted(tops):
        if any(top.startswith(other + "/") for other in tops):
            continue
        for folder, folders, files in os.walk(os.path.join(ROOT, top) if top else ROOT):
            folders[:] = [name for name in folders if name not in UNSEARCHED and not name.startswith(".")]
            for name in files:
                path = os.path.join(folder, name)
                rel = os.path.relpath(path, ROOT).replace(os.sep, "/")
                for source, target in moved:
                    if rel == source or rel.startswith(source + "/"):
                        rel = target + rel[len(source):]
                if ("/" + rel).endswith(kinds) and not (rel.endswith(".json") and name != "package.json" and os.path.getsize(path) > DATA):
                    yield rel, path


def references(everywhere):
    """(source that deletes, remaining file, what it says, deleted file or emptied folder) after all edits."""
    if not deleted:
        return []
    gone = dict(deleted)
    folders = {"/".join(parts[:at]) for parts in (rel.split("/") for rel in deleted) for at in range(1, len(parts))}
    for folder in sorted(folders, key=lambda folder: -folder.count("/")):
        try:
            held = [folder + "/" + name for name in os.listdir(os.path.join(ROOT, folder)) if name != ".DS_Store"]
        except OSError:
            continue
        if all(path in gone for path in held) and not any(file.startswith(folder + "/") for file in new_files):
            gone[folder] = next((gone[path] for path in held if path in gone), "")
    needles, near = set(), set()
    for rel in gone:
        parts = rel.split("/")
        at = len(parts) - 1
        while at and parts[at].split(".")[0] in COMMON:
            at -= 1
        needles.add(parts[at].split(".")[0])
        near.add("/".join(parts[:at + 1] if at < len(parts) - 1 else parts[:at]) + "/")

    def there(rel):
        moving = [source + rel[len(target):] for source, target in moved if rel == target or rel.startswith(target + "/")]
        return rel in new_files or (rel not in deleted and (rel in overlay or any(os.path.exists(os.path.join(ROOT, path)) for path in [rel] + moving)))

    named = re.compile(r"(?:[/\"'`]|\bmod\s+(?:r#)?)(?:" + "|".join(map(re.escape, sorted(needles))) + r")(?![\w-])")
    found = set()

    def judge(rel, said, candidates):
        """True when the candidates settle what `said` means."""
        for candidate in candidates:
            if candidate in gone and not (candidate in new_files):
                found.add((gone[candidate], rel, said, candidate))
                return True
            if there(candidate):
                return True
        return False

    def join(folder, path):
        joined = posixpath.normpath(posixpath.join(folder, path))
        return "" if joined == "." else joined

    tops = {""} if everywhere else {scope(rel) for rel in deleted}

    def every():
        seen = set()
        for rel, path in tree(tops, SEARCHED if everywhere else NEARBY):
            seen.add(rel)
            yield rel, path
        for rel in new_files:
            if rel not in seen and ("/" + rel).endswith(SEARCHED if everywhere else NEARBY):
                yield rel, None

    for rel, path in every():
        if rel in deleted:
            continue
        if rel in overlay:
            source = overlay[rel]
        elif path is None:
            source = new_files[rel][1]
        else:
            try:
                with real_open(path, encoding="utf-8") as handle:
                    source = handle.read()
            except (UnicodeDecodeError, OSError):
                continue
        if not (any(needle in source for needle in needles) and named.search(source)) and not any(rel.startswith(folder) for folder in near):
            continue
        folder, name, rust = posixpath.dirname(rel), posixpath.basename(rel), rel.endswith(".rs")
        ancestors = [folder]
        while ancestors[-1]:
            ancestors.append(posixpath.dirname(ancestors[-1]))
        manifest = next((at for at in ancestors if os.path.exists(os.path.join(ROOT, at, "Cargo.toml"))), folder)
        scopes, mount, said = [folder], None, []
        for token in TOKEN["rs" if rust else ""].finditer(source):
            group = token.groupdict()
            if group.get("path"):
                mount = group["path"][1:-1]
            elif group.get("mod"):
                if group["open"] == "{":
                    scopes.append(join(scopes[-1], mount if mount is not None else group["mod"]))
                elif mount is not None:
                    judge(rel, f'#[path = "{mount}"]', [join(scopes[-1], mount)])
                else:
                    stem = name[:-3]
                    judge(rel, f"mod {group['mod']};", [join(at, f"{group['mod']}{end}") for at in (scopes[-1], join(scopes[-1], stem)) for end in (".rs", "/mod.rs", "/🦀️.rs")])
                mount = None
            elif group.get("text"):
                said.append(group["text"][1:-1])
            elif token.group(0) == "{":
                scopes.append(scopes[-1])
            elif token.group(0) == "}" and len(scopes) > 1:
                scopes.pop()
        if name == "package.json":
            said = [word for value in said for word in value.split()]
        unsettled = []
        for value in said:
            if not value or "\n" in value or len(value) > 400 or ("/" not in value and not value.endswith(SEARCHED)):
                continue
            if value.startswith("."):
                bases = [folder] + ([manifest] if rust else [])
            else:
                bases = ancestors if "/" in value else [folder]
            ends = [""] if rust or not value.startswith(".") else ["", ".ts", ".tsx", "/index.ts", "/🟦️.ts", "/🟦️.tsx"]
            if value.endswith(".js") and not rust:
                ends += ["/../" + posixpath.basename(value)[:-3] + ".ts"]
            candidates = [join(at, value) + end if not end.startswith("/..") else posixpath.normpath(join(at, value) + end) for at in bases for end in ends]
            candidates = [candidate for candidate in candidates if candidate and (not os.path.isdir(os.path.join(ROOT, candidate)) or candidate in gone)]
            if not judge(rel, value, candidates):
                unsettled.append(value)
        if name not in SCRIPTS:
            continue
        bound = {}
        calls = re.compile(r'''(?:\b(?:const|let)\s+(\w+)\s*=\s*)?\bjoin\(\s*([\w.]+)\s*((?:,\s*(?:"[^"\n]*"|'[^'\n]*')\s*)+)\)''')
        joined = []
        for call in calls.finditer(source):
            tail = "/".join(part[1:-1] for part in re.findall(r''''[^'\n]*'|"[^"\n]*"''', call.group(3)))
            head = bound.get(call.group(2))
            if call.group(1):
                bound[call.group(1)] = join(head, tail) if head else tail
            joined.append((head, tail, [part[1:-1] for part in re.findall(r''''[^'\n]*'|"[^"\n]*"''', call.group(3))]))
        covered = {part for _, _, parts in joined for part in parts}
        wanted = [(head, tail) for head, tail, parts in joined if any(part in unsettled for part in parts)]
        wanted += [(None, value) for value in unsettled if value not in covered]
        for head, value in wanted:
            value = posixpath.normpath(value)
            if "/" not in value or value.startswith("."):
                continue
            for target in gone:
                if not target.endswith("/" + value):
                    continue
                prefix = target[:-len(value) - 1]
                marks = [head] if head else [posixpath.normpath(other) for other in said if "/" in other and other != value]
                if any(prefix == mark or prefix.endswith("/" + mark) for mark in marks):
                    found.add((gone[target], rel, value, target))
    return sorted(found)


class Sink(io.BytesIO):
    def __init__(self, rel, kind, sink):
        super().__init__()
        self.rel, self.kind, self.sink = rel, kind, sink

    def write(self, data):
        return super().write(data.encode("utf-8") if isinstance(data, str) else data)

    def close(self):
        if not self.closed:
            self.sink[self.rel] = self.getvalue().decode("utf-8", "surrogateescape")
        super().close()


def sandbox_open(written):
    def opened(file, mode="r", *args, **kwargs):
        rel = key(file) if not isinstance(file, int) else None
        if rel is None:
            return real_open(file, mode, *args, **kwargs)
        if set(mode) & set("wax"):
            return Sink(rel, mode, written)
        current = written.get(rel, overlay.get(rel))
        if current is None:
            return real_open(file, mode, *args, **kwargs)
        return io.BytesIO(current.encode("utf-8", "surrogateescape")) if "b" in mode else io.StringIO(current)
    return opened


def execute(path, argv):
    """Runs a prepared script against the overlay; answers its globals, what it would write and why it stopped."""
    written, said = {}, io.StringIO()
    opened = sandbox_open(written)
    saved = (builtins.open, io.open, os.makedirs, shutil.copyfile, sys.argv, sys.stdout, os.path.exists, pathlib.Path.read_text, pathlib.Path.write_text, pathlib.Path.read_bytes, pathlib.Path.write_bytes)

    def copy(source, target, **_):
        with opened(source, "rb") as reader:
            data = reader.read()
        with opened(target, "wb") as writer:
            writer.write(data)

    def save(path, data, *_, **__):
        with opened(path, "wb") as writer:
            writer.write(data)
        return len(data)

    space, problem = {"__name__": "__main__", "__file__": os.path.join(HERE, path)}, None
    try:
        source = real_open(os.path.join(HERE, path), encoding="utf-8").read()
        builtins.open = io.open = opened
        os.makedirs, shutil.copyfile = (lambda *a, **k: None), copy
        pathlib.Path.read_text = lambda self, *a, **k: opened(self, "r", encoding="utf-8").read()
        pathlib.Path.read_bytes = lambda self: opened(self, "rb").read()
        pathlib.Path.write_text = pathlib.Path.write_bytes = save
        sys.argv, sys.stdout = [path] + argv, said
        exec(compile(source, path, "exec"), space)
    except SystemExit as stop:
        if stop.code not in (None, 0):
            problem = (str(stop.code) if isinstance(stop.code, str) else "") + "\n" + said.getvalue()
    except Exception:
        problem = traceback.format_exc(limit=-3)
    finally:
        (builtins.open, io.open, os.makedirs, shutil.copyfile, sys.argv, sys.stdout, os.path.exists, pathlib.Path.read_text, pathlib.Path.write_text, pathlib.Path.read_bytes, pathlib.Path.write_bytes) = saved
    return space, written, problem, said.getvalue()


def resolve(path, aliases):
    head, _, tail = path.partition("/")
    known = {**ALIASES, **aliases}
    if head in known:
        return known[head] + "/" + tail
    for base in ("", S + "/", E + "/", D + "/"):
        if text(base + path) is not None:
            return base + path
    return path


def blocks(name, plan, aliases):
    """The edits and new files of a Markdown plan up to its later part, and the lines that change a file only in words."""
    edits, prose, lines = [], [], original(os.path.relpath(os.path.join(HERE, plan), ROOT)).split("\n")
    for alias, target in re.findall(r"`([A-Za-z]{1,2})` = `([^`]+)`", "\n".join(lines[:25])):
        if alias not in ALIASES and alias not in aliases:
            head, _, tail = target.partition("/")
            aliases = {**aliases, alias: ALIASES[head] + "/" + tail if head in ALIASES and tail else target}
    path, note, stop = None, "", STOP.get(name, LATER)
    at = next((at for at, line in enumerate(lines) if name in START and START[name].match(line)), len(lines) if name in START else 0)
    if name in START and at == len(lines):
        return [], [(1, "its first heading is missing, so nothing of it was read")]

    def fence(start):
        mark = FENCE.match(lines[start]).group(1)
        end = start + 1
        while end < len(lines) and lines[end].rstrip() != mark:
            end += 1
        return "\n".join(lines[start + 1:end]), end + 1

    def following(start):
        while start < len(lines) and not lines[start].strip():
            start += 1
        return start

    while at < len(lines):
        line = lines[at]
        if stop.match(line):
            break
        found = FILE.findall(line)
        if found and (line.startswith(("#", "**", "`")) or line.startswith("- `")):
            path, note = found[0], line
            if "New file" in line:
                begin = at + 1
                while begin < len(lines) and not FENCE.match(lines[begin]) and not lines[begin].startswith(("**", "#", "Find:")):
                    begin += 1
                if begin < len(lines) and FENCE.match(lines[begin]):
                    body, at = fence(begin)
                    new_files.setdefault(resolve(path, aliases), (name, body + "\n"))
                    continue
        is_find = line.strip() == "Find:"
        if is_find or (FENCE.match(line) and path):
            begin = following(at + 1) if is_find else at
            if begin < len(lines) and FENCE.match(lines[begin]):
                old, after = fence(begin)
                after = following(after)
                word = lines[after].strip() if after < len(lines) else ""
                if word == "→" or (is_find and word.startswith("Replace")):
                    begin = following(after + 1)
                    if begin < len(lines) and FENCE.match(lines[begin]):
                        new, at = fence(begin)
                        every = re.search(r"every occurrence \((\d+)\)", note)
                        edits.append((resolve(path, aliases), old, new, f"line {after}", int(every.group(1)) if every else 1))
                        continue
                at = after
                continue
        elif re.search(r"\b(add|append|insert|replace|gets?|mount|after|before|beside|becomes?)\b|→|✅", line) and "`" in line and not line.startswith(("Find", "Replace", "**New")):
            prose.append((at + 1, line.strip()))
        at += 1
    return edits, prose


def listed(name, path, wanted, used):
    """The edits of a JSON list (`🧾️edits/README.md`), all of them or those whose id is or starts with one of `wanted`, in that order."""
    plan = json.loads(original(os.path.relpath(os.path.join(HERE, path), ROOT)))
    edits = [(str(edit["id"]), edit) for edit in plan["edits"]]
    if wanted is not None:
        edits = [pair for want in wanted for pair in edits if pair[0] == want or (want.endswith(".") and pair[0].startswith(want))]
    taken = used.setdefault(path, {str(edit["id"]) for edit in plan["edits"]})
    taken -= {number for number, _ in edits}
    moved.extend((move["from"], move["to"]) for move in plan.get("moves", []))
    if not taken:
        doomed.extend(plan.get("deletes", []))
    return [(edit["file"], edit["find"], edit["replace"], "edit " + number, 1) for number, edit in edits], [(at + 1, line) for at, line in enumerate(plan.get("open", []))]


class Lines:
    """The lines of one file with the source that wrote each, and which source removed or changed an original line."""

    def __init__(self, base):
        self.rows = [(line, None, index) for index, line in enumerate(base.split("\n"))]
        self.removed = {}

    def update(self, after, name, report, rel):
        before, now = [row[0] for row in self.rows], after.split("\n")
        rows = []
        for tag, a, b, c, d in difflib.SequenceMatcher(None, before, now, autojunk=False).get_opcodes():
            if tag == "equal":
                rows += self.rows[a:b]
                continue
            for line, owner, index in self.rows[a:b]:
                if owner and owner != name:
                    report["overlaps"].append((owner, name, rel, line.strip()[:150]))
                if index is not None:
                    self.removed.setdefault(index, name)
            origin = next((row[2] for row in self.rows[a:b] if row[2] is not None), None)
            rows += [(line, name, origin if at == 0 else None) for at, line in enumerate(now[c:d])]
        self.rows = rows

    def writers(self, base, old):
        """Who changed the original lines that held `old`."""
        at = base.find(old)
        if at < 0:
            return []
        first = base.count("\n", 0, at)
        span = range(first, first + old.count("\n") + 1)
        held = [place for place, row in enumerate(self.rows) if row[2] in span]
        between = {row[1] for row in self.rows[held[0]:held[-1] + 1] if row[1]} if held else set()
        return sorted(between | {self.removed[line] for line in span if line in self.removed})

    def holders(self, old, now):
        at = now.find(old)
        first = now.count("\n", 0, at)
        return sorted({row[1] for row in self.rows[first:first + old.count("\n") + 1] if row[1]})


NAMES = {
    "command": (re.compile(r'"(\w+)" as "([\w-]+)" =>'), lambda m: m.group(1), ("✏️editor/🦀️.rs",)),
    "command job": (re.compile(r'\.action_interactive_job\("(\w+)"'), lambda m: m.group(1), ("🛂️manifest/🦀️.rs",)),
    "tool": (re.compile(r'drawing_utility\("(\w+)"'), lambda m: m.group(1), ("🛂️manifest/🦀️.rs",)),
    "shortcut": (re.compile(r'(?:keybinding(?:_with_args)?\(|keys: Some\()"([^"]+)"'), lambda m: m.group(1), ("🛂️manifest/🦀️.rs",)),
    "label": (re.compile(r"^\s*(\w+): native_en ", re.M), lambda m: m.group(1), ("🗣️terminology/🦀️.rs",)),
    "notice": (re.compile(r'\(\s*"(drawing\.[\w.-]+)",\s*LocalizedLabel'), lambda m: m.group(1), ("📢️fault-notices/🦀️.rs",)),
}


def modules(source):
    """`mod` names with the braces around them, so equal names in different scopes do not count as twice."""
    found, scope = [], []
    for match in re.finditer(r'//[^\n]*|"(?:\\.|[^"\\\n])*"|\bmod\s+(\w+)\s*([;{])|[{}]', source):
        token = match.group(0)
        if match.group(1):
            found.append((".".join(scope) + "::" + match.group(1), match.start()))
            if match.group(2) == "{":
                scope.append(match.group(1))
        elif token == "{":
            scope.append("")
        elif token == "}" and scope:
            scope.pop()
    return found


def occurrences(rel, source):
    names = {}
    for kind, (pattern, pick, suffixes) in NAMES.items():
        if rel.endswith(suffixes):
            for match in pattern.finditer(source):
                names.setdefault((kind, pick(match)), []).append(source.count("\n", 0, match.start()))
    if rel.endswith(".rs"):
        for name, at in modules(source):
            names.setdefault(("module", name), []).append(source.count("\n", 0, at))
        for block in re.finditer(r"(?:\[|vec!\[|&\[)((?:\s*\"[^\"\n]+\"(?:\.into\(\))?\s*,?){4,})\s*\]", source):
            row, entries = source.count("\n", 0, block.start()), re.findall(r'"([^"\n]+)"', block.group(1))
            for entry in {entry for entry in entries if entries.count(entry) > 1}:
                names.setdefault(("list entry", entry), []).extend([row] * entries.count(entry))
        for start in re.finditer(r"\.(?:with_args|options)\(", source):
            block = source[start.start():start.start() + 20000]
            block = block[: re.search(r"\n            \.\w|\Z", block[1:]).start() + 1]
            options = [(match.group(1), source.count("\n", 0, start.start() + match.start())) for match in re.finditer(r'ActionArgOption::new\("([^"]+)"', block)]
            for option, row in options:
                if sum(other == option for other, _ in options) > 1:
                    names.setdefault(("option", option), []).append(row)
    return names


def sequence(source, pattern, known):
    """The longest run of `known` names in `source` whose rows follow each other in one list."""
    best, run, last = [], [], None
    for match in re.finditer(pattern, source):
        if match.group(1) not in known:
            continue
        if last is not None and re.search(r"\]\s*;|\bfn ", source[last:match.start()]):
            run = []
        run = run + [match.group(1)]
        last = match.end()
        best = run if len(run) > len(best) else best
    return best


def blanked(source, rust):
    """`source` with strings, characters, regular expressions and comments replaced by spaces; positions and line breaks stay."""
    out, at, size, templates = list(source), 0, len(source), []

    def blank(start, end):
        for place in range(start, min(end, size)):
            if out[place] not in "\r\n":
                out[place] = " "

    while at < size:
        here, two, start = source[at], source[at:at + 2], at
        if two == "//":
            end = source.find("\n", at)
            at = size if end < 0 else end
            blank(start, at)
        elif two == "/*":
            depth, at = 1, at + 2
            while at < size and depth:
                if rust and source.startswith("/*", at):
                    depth, at = depth + 1, at + 2
                elif source.startswith("*/", at):
                    depth, at = depth - 1, at + 2
                else:
                    at += 1
            blank(start, at)
        elif rust and (raw := RAW.match(source, at)) and not (at and (source[at - 1].isalnum() or source[at - 1] == "_")):
            end = source.find('"' + raw.group(1), raw.end())
            at = size if end < 0 else end + 1 + len(raw.group(1))
            blank(start, at)
        elif rust and here == "'":
            literal = CHARACTER.match(source, at)
            at = literal.end() if literal else at + 1
            blank(start, at)
        elif here == '"' or (not rust and here == "'"):
            at += 1
            while at < size and source[at] != here and (rust or source[at] != "\n"):
                at += 2 if source[at] == "\\" else 1
            at += 1
            blank(start, at)
        elif not rust and (here == "`" or (here == "}" and templates and templates[-1] == 0)):
            if here == "}":
                templates.pop()
            at += 1
            while at < size and source[at] != "`" and not source.startswith("${", at):
                at += 2 if source[at] == "\\" else 1
            if source.startswith("${", at):
                templates.append(0)
                at += 2
            else:
                at += 1
            blank(start, at)
        elif not rust and here == "/" and (before := "".join(out[max(0, at - 40):at]).rstrip()) is not None and (not before or before[-1] in "(,=:[!&|?{};+-*%~^>" or re.search(r"\b(?:return|typeof|case|in|of)$", before)) and (literal := REGEX.match(source, at)):
            at = literal.end()
            blank(start, at)
        else:
            if templates and here in "{}":
                templates[-1] += 1 if here == "{" else -1
            at += 1
    return "".join(out)


def unbalanced(code):
    stack = []
    for at, here in enumerate(code):
        if here in "([{":
            stack.append((here, at))
        elif here in ")]}":
            if not stack or stack[-1][0] != "([{"[")]}".index(here)]:
                return code.count("\n", 0, at) + 1, here
            stack.pop()
    return (code.count("\n", 0, stack[-1][1]) + 1, stack[-1][0]) if stack else None


def parts(code, start, end):
    """The comma separated entries of a struct or enum body as (start, end)."""
    depth, begin, found = 0, start, []
    for at in range(start, end):
        here = code[at]
        if here in "([{<":
            depth += 1
        elif here in ")]}" or (here == ">" and code[at - 1] not in "-="):
            depth -= 1
        elif here == "," and depth == 0:
            found.append((begin, at))
            begin = at + 1
    return found + [(begin, end)]


def imported(path, prefix=""):
    """The local names a Rust `use` brings in."""
    path = path.strip()
    if "{" in path and path.endswith("}"):
        head, inner = path[:path.index("{")], path[path.index("{") + 1:-1]
        return [name for start, end in parts(inner, 0, len(inner)) for name in imported(inner[start:end], prefix + head)] if inner.strip() else []
    name = path.split(" as ")[-1].strip().split("::")[-1].strip()
    return [] if name in ("", "*", "_") else [prefix.rstrip(":").split("::")[-1]] if name == "self" else [name]


def rust_items(source, code):
    """(scope, kind, name, cfg) -> positions of every item that may exist only once in its scope."""
    items, scopes, begin = {}, [("module", "")], 0

    def note(kind, name, start, head=None):
        text_of = source[start:start + len(head)] if head is not None else ""
        cfg = " ".join(re.findall(r"#\[cfg[^\n]*?\)\]", text_of))
        items.setdefault((" > ".join(label for _, label in scopes if label), kind, name, cfg), []).append(start + (len(head) - len(head.lstrip()) if head else 0))

    for at, here in enumerate(code):
        if here not in "{};":
            continue
        head, start = code[begin:at], begin
        kind = scopes[-1][0]
        if here == "}":
            if len(scopes) > 1:
                scopes.pop()
            begin = at + 1
            continue
        plain = re.sub(r"#!?\[(?:[^\[\]]|\[[^\[\]]*\])*\]", lambda m: " " * len(m.group(0)), head)
        item = RUST_ITEM.match(plain) if kind in ("module", "impl") else None
        if item and not (here == ";" and item.group(1) == "fn" and kind == "module"):
            note({"struct": "type", "enum": "type", "union": "type", "trait": "type", "type": "type", "static": "const"}.get(item.group(1), item.group(1)), item.group(2), start, head)
        if here == ";":
            if kind == "module" and (use := re.match(r"\s*(?:pub(?:\([^)]*\))?\s+)?use\s+(.*)$", plain, re.S)):
                for name in imported(use.group(1)):
                    note("use", name, start, head)
            begin = at + 1
            continue
        if kind in ("use", "skip", "fn"):
            scopes.append((kind, ""))
        elif re.match(r"\s*(?:pub(?:\([^)]*\))?\s+)?use\s", plain):
            end = code.find(";", at)
            for name in imported(re.sub(r"^\s*(?:pub(?:\([^)]*\))?\s+)?use\s+", "", plain) + code[at:end]):
                note("use", name, start, head)
            scopes.append(("use", ""))
        elif item and item.group(1) == "mod":
            scopes.append(("module", "mod " + item.group(2)))
        elif item and item.group(1) == "trait":
            scopes.append(("impl", "trait " + item.group(2)))
        elif item and item.group(1) in ("struct", "enum", "union"):
            depth, end = 1, at + 1
            while end < len(code) and depth:
                depth += {"{": 1, "}": -1}.get(code[end], 0)
                end += 1
            scopes.append(("skip", item.group(1) + " " + item.group(2)))
            for first, last in parts(code, at + 1, end - 1):
                entry = re.sub(r"#\[(?:[^\[\]]|\[[^\[\]]*\])*\]", lambda m: " " * len(m.group(0)), code[first:last])
                if name := re.match(r"\s*(?:pub(?:\([^)]*\))?\s+)?(?:r#)?(\w+)", entry):
                    note("variant" if item.group(1) == "enum" else "field", name.group(1), first, code[first:last])
        elif kind == "module" and re.search(r"\bimpl\b", plain):
            scopes.append(("impl", " ".join(plain.split())))
        else:
            scopes.append(("skip", ""))
        begin = at + 1
    return items


def script_items(source, code):
    """Top-level names of a TypeScript file; overloads and merged interfaces are allowed to repeat."""
    items, depth, last = {}, [0] * (len(code) + 1), 0
    for at, here in enumerate(code):
        last += {"(": 1, "[": 1, "{": 1, ")": -1, "]": -1, "}": -1}.get(here, 0)
        depth[at + 1] = last
    for match in re.finditer(r"(?m)^[ \t]*(?:export\s+)?(?:default\s+)?(?:declare\s+)?(?:abstract\s+)?(?:async\s+)?(const enum|function\s*\*?|class|const|let|var|type|enum)\s+([A-Za-z_$][\w$]*)", code):
        if depth[match.start()]:
            continue
        kind = match.group(1).split()[0].rstrip("*")
        if kind == "function":
            end = next((at for at in range(match.end(), len(code)) if depth[at] == 0 and code[at] in "{;\n" and (code[at] != "\n" or code[match.end():at].rstrip().endswith(";"))), len(code))
            if end < len(code) and code[end] != "{":
                continue
        for space in {"type": ["type"], "class": ["value", "type"], "enum": ["value", "type"]}.get(kind, ["value"]):
            items.setdefault(("", space, match.group(2), ""), []).append(match.start())
    for match in re.finditer(r"(?m)^import\s+(type\s+)?([^;]*?)\s+from\b", code):
        names, body = [], match.group(2)
        if "{" in body:
            names = [part.split(" as ")[-1].strip() for part in body[body.index("{") + 1:body.rindex("}") if "}" in body else None].split(",")]
            body = body[:body.index("{")]
        names += [part.split(" as ")[-1].strip() for part in body.split(",")]
        for name in names:
            typed = bool(match.group(1)) or name.startswith("type ")
            if name := name.replace("type ", "").strip():
                for space in ["type"] if typed else ["value"]:
                    items.setdefault(("", space, name, ""), []).append(match.start())
    return items


def structure(rel, source):
    rust = rel.endswith(".rs")
    code = blanked(source, rust)
    return (rust_items if rust else script_items)(source, code), unbalanced(code)


def closed_lists(value, path=""):
    if isinstance(value, dict):
        for name, item in value.items():
            yield from closed_lists(item, path + "." + name)
    elif isinstance(value, list):
        if path.endswith(".enum") and all(isinstance(item, str) for item in value):
            for item in sorted({item for item in value if value.count(item) > 1}):
                yield path, item
        for index, item in enumerate(value):
            yield from closed_lists(item, f"{path}[{index}]")


def torn(done):
    """The lists whose `with` partner is not registered, or applied without them: such lists go in only together."""
    names, found = [name for name, *_ in SOURCES], []
    for name, _, kind, path, _ in SOURCES:
        file = os.path.join(HERE, "🧾️edits", f"{path}.json")
        if kind != "list" or not os.path.exists(file):
            continue
        with open(file, encoding="utf-8") as handle:
            for partner in json.load(handle).get("with", []):
                if partner not in names:
                    found.append((name, f"goes in only with {partner}, which is not registered"))
                elif (partner in done) != (name in done):
                    found.append((name, f"goes in only with {partner}; one of them is applied without the other"))
    return found


def main():
    only = sys.argv[sys.argv.index("--only") + 1] if "--only" in sys.argv else ""
    dump = sys.argv[sys.argv.index("--dump") + 1] if "--dump" in sys.argv else None
    show = 10_000 if "--all" in sys.argv else 12
    report = {"failed": [], "overlaps": [], "builds on": [], "scripts": [], "prose": {}, "counts": {}, "deletes": []}
    histories, bases, used = {}, {}, {}

    def history(rel):
        if rel not in histories:
            bases[rel] = base(rel) or ""
            histories[rel] = Lines(bases[rel])
        return histories[rel]

    def commit(name, rel, after):
        if rel in deleted:
            report["deletes"].append((name, rel, "written after " + deleted[rel] + " deleted it"))
        elif after != text(rel):
            history(rel).update(after, name, report, rel)
            overlay[rel] = after

    held = original(os.path.relpath(os.path.join(HERE, "🧾️edits", "applied.json"), ROOT))
    done = set(json.loads(held)) if held else set()
    print("Already applied to the tree and skipped: " + (", ".join(sorted(done)) or "nothing"))
    apart = torn(done)
    for name, why in apart:
        print(f"Lists torn apart: {name} {why}")
    for name, owner, kind, path, extra in SOURCES:
        if name in done:
            continue
        path = f"🧾️edits/{path}.json" if kind == "list" else path
        if not os.path.exists(os.path.join(HERE, path)):
            report["scripts"].append((name, "not there yet: " + path))
            continue
        if kind == "script":
            space, written, problem, said = execute(path, extra)
            if problem:
                report["scripts"].append((name, problem.strip()))
            report["counts"][name] = len(written)
            for rel, after in written.items():
                commit(name, rel, after)
            continue
        edits, prose = listed(name, path, extra, used) if kind == "list" else blocks(name, path, dict(extra))
        report["counts"][name], report["prose"][name] = len(edits), prose
        for rel, old, new, place, wanted in edits:
            if rel in deleted:
                report["deletes"].append((name, rel, f"{place} targets a file that {deleted[rel]} deletes"))
                continue
            now = text(rel)
            if now is None:
                now = new_files.get(rel, (None, None))[1]
            if now is None:
                report["failed"].append((name, rel, place, "no such file", old, [], 0))
                continue
            count = now.count(old)
            if count != wanted:
                report["failed"].append((name, rel, place, count, old, history(rel).writers(bases[rel], old), bases[rel].count(old)))
                continue
            for other in history(rel).holders(old, now):
                if other != name:
                    report["builds on"].append((name, other, rel, place))
            commit(name, rel, now.replace(old, new))
        report["deletes"] += delete(name, doomed)
        doomed.clear()

    if "--state" in sys.argv:
        print(json.dumps({"files": {**{rel: body for rel, (_, body) in new_files.items()}, **overlay}, "deleted": sorted(deleted), "moved": moved}))
        return 0

    def shown(title, rows, line):
        print(f"\n## {title}: {len(rows)}")
        for row in rows[:show]:
            print("- " + line(row))
        if len(rows) > show:
            print(f"- … {len(rows) - show} more (--all)")

    def short(rel):
        for alias in ("CP", "G", "SC", "E", "S", "H", "D"):
            if rel.startswith(ALIASES[alias] + "/"):
                return alias + rel[len(ALIASES[alias]):]
        return rel

    print("# Prepared edits applied in memory, nothing written")
    print("Edits per source (scripts: files): " + ", ".join(f"{name} {count}" for name, count in report["counts"].items()))
    keep = lambda *names: not only or any(only in name for name in names)
    shown("Scripts that stop or are missing", [row for row in report["scripts"] if keep(row[0])], lambda row: f"{row[0]} ({OWNERS[row[0]]}): {row[1][:1200]}")
    shown("Find texts that do not occur as often as planned (once, unless the plan says otherwise)", [row for row in report["failed"] if keep(row[0])], lambda row: f"{row[0]} ({OWNERS[row[0]]}), {row[2]}, `{short(row[1])}`: {row[3]} now, {row[6]} in the tree" + (f", changed before by {', '.join(row[5])}" if row[5] else "") + f": {row[4].strip()[:140]!r}")
    shown("Lines one source changes after another wrote them", sorted({row for row in report["overlaps"] if keep(row[0], row[1])}), lambda row: f"{row[1]} changes a line of {row[0]} in `{short(row[2])}`: {row[3]!r}")
    pairs = {}
    for name, other, rel, _ in report["builds on"]:
        pairs[name, other, rel] = pairs.get((name, other, rel), 0) + 1
    shown("Find texts that need another source first", sorted(pairs.items()), lambda row: f"{row[0][0]} needs {row[0][1]} in `{short(row[0][2])}` ({row[1]})")

    twice, order, dangling, broken, codes, laws_differ = [], [], [], [], [], []
    for rel, after in sorted(overlay.items()):
        before = occurrences(rel, bases.get(rel, ""))
        rows = histories[rel].rows
        for (kind, name), places in sorted(occurrences(rel, after).items()):
            if len(places) > 1 and len(places) > len(before.get((kind, name), [])):
                twice.append((kind, name, rel, sorted({rows[place][1] or "tree" for place in places})))
        if rel.endswith("✏️editor/🦀️.rs"):
            known = [match.group(1) for match in NAMES["command"][0].finditer(bases[rel])]
            final = [match for match in NAMES["command"][0].finditer(after)]
            last = max((at for at, match in enumerate(final) if match.group(1) in known), default=-1)
            order += [(match.group(1), rel, rows[after.count("\n", 0, match.start())][1]) for at, match in enumerate(final) if match.group(1) not in known and at < last]
        if rel.endswith(".rs"):
            folder = os.path.dirname(rel)
            for match in re.finditer(r'#\[path\s*=\s*"([^"]+)"\]\s*\n?\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*;', after):
                owner = rows[after.count("\n", 0, match.start())][1]
                target = os.path.normpath(os.path.join(folder, match.group(1)))
                if owner and not exists(target) and "mod " not in re.sub(r"(?m)^\s*//.*$", "", after[:match.start()]).rsplit("\n", 2)[-1]:
                    dangling.append((owner, rel, match.group(1)))
        if rel.endswith(".json"):
            try:
                broken += [(rel, f"{path}: {item!r} twice") for path, item in closed_lists(json.loads(after))]
            except ValueError as error:
                broken.append((rel, "no longer JSON: " + str(error)))
    for path, left in used.items():
        if left:
            report["scripts"].append((next(name for name, _, kind, source, _ in SOURCES if kind == "list" and source in path), f"{path}: edits that no step applies: {', '.join(sorted(left))}"))
    table = NAMES["command"][0].findall(text(E + "/🦀️.rs") or "")
    laws = text(E + "/🧪️tests/🔬️unit/⌨️command-laws/🦀️.rs") or ""
    types = [match.group(1) for match in re.finditer(r'"\w+" as "[\w-]+" => \w+::(\w+)', text(E + "/🦀️.rs") or "")]
    for title, wanted, listed_rows in (("ids", [kebab for _, kebab in table], sequence(laws, r'"([a-z][a-z0-9-]*)",', {kebab for _, kebab in table})), ("samples", types, sequence(laws, r"DrawingCommand::(\w+)\(", set(types)))):
        at = next((at for at, pair in enumerate(zip(wanted, listed_rows)) if pair[0] != pair[1]), min(len(wanted), len(listed_rows)))
        if wanted != listed_rows:
            laws_differ.append((title, at, wanted[at] if at < len(wanted) else "nothing", listed_rows[at] if at < len(listed_rows) else "nothing", len(wanted), len(listed_rows)))
    notices = text(S + "/🧬️schema/📢️fault-notices/🦀️.rs") or ""
    for rel, rows in [(rel, histories[rel].rows) for rel in overlay if rel.endswith(".rs") and "/🧪️tests/" not in rel] + [(rel, [(line, name, None) for line in body.split("\n")]) for rel, (name, body) in new_files.items()]:
        for line, owner, _ in rows:
            for code in re.findall(r'Fault::from\("(drawing\.[\w.-]+)"\)', line) if owner else []:
                if f'"{code}"' not in notices:
                    codes.append((owner, code, rel))
    items_twice, uneven = [], []
    for rel, after in [(rel, overlay[rel]) for rel in sorted(overlay)] + [(rel, body) for rel, (_, body) in new_files.items() if rel not in overlay]:
        if not rel.endswith((".rs", ".ts", ".tsx")):
            continue
        before_items, before_uneven = structure(rel, bases.get(rel, ""))
        after_items, after_uneven = structure(rel, after)
        for item, places in after_items.items():
            if len(places) > max(1, len(before_items.get(item, []))):
                at_rows = [after.count("\n", 0, place) for place in places]
                owners = [histories[rel].rows[row][1] or "tree" for row in at_rows] if rel in histories else [new_files[rel][0]]
                items_twice.append((item, rel, [row + 1 for row in at_rows], sorted(set(owners))))
        if after_uneven:
            uneven.append((rel, after_uneven, bool(before_uneven), sorted({row[1] for row in histories[rel].rows if row[1]}) if rel in histories else [new_files[rel][0]]))
    shown("Items defined twice in one scope", [row for row in items_twice if keep(*row[3])], lambda row: f"{row[0][1]} `{row[0][2]}` in `{short(row[1])}`" + (f", {row[0][0][:80]}" if row[0][0] else "") + f", lines {', '.join(map(str, row[2]))} after all edits, by {', '.join(row[3])}")
    repeated = [(rel, at + 1, rows[at][0].strip(), rows[at][1]) for rel in sorted(overlay) if rel.endswith((".rs", ".ts", ".tsx")) for rows in [histories[rel].rows] for at in range(1, len(rows)) if rows[at][0] == rows[at - 1][0] and rows[at][1] and re.search(r"\w.*[;,]\s*$", rows[at][0]) and len(rows[at][0].strip()) > 12]
    shown("Identical lines inserted one after the other", [row for row in repeated if keep(row[3])], lambda row: f"`{short(row[0])}`, line {row[1]} after all edits, by {row[3]}: {row[2][:140]!r}")
    shown("Files with unbalanced brackets", [row for row in uneven if not row[2] and keep(*row[3])], lambda row: f"`{short(row[0])}`: `{row[1][1]}` in line {row[1][0]} after all edits, touched by {', '.join(row[3])}")
    unread = [row for row in uneven if row[2]]
    shown("Files whose brackets cannot be judged (already uneven for this reader in the tree)", unread, lambda row: f"`{short(row[0])}`")
    shown("Names defined twice", [row for row in twice if keep(*row[3])], lambda row: f"{row[0]} `{row[1]}` in `{short(row[2])}`, by {', '.join(row[3])}")
    shown("Commands not appended at the end (row order is the binary number)", [row for row in order if keep(row[2] or "")], lambda row: f"`{row[0]}` by {row[2]}")
    shown("Command laws that differ from the command table", laws_differ, lambda row: f"{row[0]}: row {row[1] + 1} is `{row[3]}`, the table has `{row[2]}` ({row[5]} listed, {row[4]} commands)")
    shown("Mounted files that do not exist", [row for row in dangling if keep(row[0])], lambda row: f"{row[0]}: `{row[2]}` from `{short(row[1])}`")
    shown("JSON files that break or list a value twice", broken, lambda row: f"`{short(row[0])}`: {row[1]}")
    endings = [(rel, sum(row[0].endswith("\r") for row in histories[rel].rows), sorted({row[1] for row in histories[rel].rows[:-1] if row[1] and not row[0].endswith("\r")})) for rel in sorted(overlay) if "\r\n" in bases.get(rel, "")]
    shown("Files with CRLF line ends that get LF lines", [row for row in endings if row[2]], lambda row: f"`{short(row[0])}` ({row[1]} CRLF lines), LF lines by {', '.join(row[2])}")
    shown("Notice codes used without a text", sorted(set(row for row in codes if keep(row[0]))), lambda row: f"{row[0]}: `{row[1]}` in `{short(row[2])}`")
    german = [(rows[at][1], rel, line.strip()[:150]) for rel in overlay for rows in [histories[rel].rows] for at, (line, owner, _) in enumerate(rows) if owner and re.search(r"\b(?:gross|Gross|grösse|Grösse|ausser|aussen|schliess|Strasse|Mass)", line)]
    shown("German texts written without ß", german, lambda row: f"{row[0]} in `{short(row[1])}`: {row[2]!r}")
    for name, prose in report["prose"].items():
        if keep(name) and prose:
            shown(f"Only described in words, not checked: {name} ({OWNERS[name]})", prose, lambda row: f"line {row[0]}: {row[1][:170]}")
    everywhere = "--all-references" in sys.argv
    stale = references(everywhere)
    searched = "the whole tree" if everywhere else ", ".join(sorted({scope(rel) for rel in deleted})) + " (--all-references searches the whole tree)"
    print(f"\nFiles deleted: {len(deleted)}" + (f"; references searched in {searched}" if deleted else ""))
    shown("Deletes that do not fit, and changes to deleted files", [row for row in report["deletes"] if keep(row[0])], lambda row: f"{row[0]}: `{short(row[1])}`: {row[2]}")
    shown("Remaining files that refer to a deleted one", [row for row in stale if keep(row[0])], lambda row: f"{row[0]} deletes `{short(row[3])}`, still named by `{short(row[1])}`: {row[2]!r}")
    if dump and dump in overlay:
        print(f"\n## {dump}\n{overlay[dump]}")
    return 1 if report["failed"] or report["scripts"] or twice or items_twice or any(not row[2] for row in uneven) or order or laws_differ or dangling or broken or report["deletes"] or stale or apart else 0


if __name__ == "__main__":
    sys.dont_write_bytecode = True
    sys.addaudithook(guard)
    sys.exit(main())
