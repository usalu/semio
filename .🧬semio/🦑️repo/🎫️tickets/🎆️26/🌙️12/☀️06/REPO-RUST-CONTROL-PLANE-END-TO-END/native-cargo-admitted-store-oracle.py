"""Verify Cargo home fixtures independently and audit the admitted-store handoff."""

import json
import re
import sqlite3
import sys
from pathlib import Path

cargo = Path(sys.argv[1])
session = cargo / "🛤️session"
with sqlite3.connect(":memory:") as database:
    for row in json.loads((session / "🧪️tests/cargo-home.json").read_text()):
        (home,) = database.execute("SELECT :store || '/cargo/home'", row).fetchone()
        assert home == row["expected"], row["name"]

consumers = {
    cargo / "🦀️.rs": ["Scratch::born(&store, request)", "bind_cargo_home(&store)", "hooks::drive(&context, &store"],
    cargo / "🎚️test/🦀️.rs": ["place(launch.store()", "bind_cargo_home(launch.store())", "ensure_registry(&context, launch.store())"],
    session / "🪝️hooks/🦀️.rs": ["cargo_home(store)", "generated_sources(context, store)", "host_guard(context, store)"],
}
for source, calls in consumers.items():
    text = source.read_text()
    assert not re.search(r"\bstore_of\s*\(", text), source
    assert all(call in text for call in calls), source

source = (session / "🦀️.rs").read_text()
assert "let partition = partition_of(root" in source and "pub(super) fn store(&self) -> &Path { &self.store }" in source
assert not re.search(r"\bstore_of\s*\(", source)
