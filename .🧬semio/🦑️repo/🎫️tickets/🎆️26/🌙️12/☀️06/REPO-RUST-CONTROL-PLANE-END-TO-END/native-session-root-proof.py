"""Verify the native compiler session path vectors through Rust and SQLite."""

import csv
import json
import os
import sqlite3
import subprocess
import sys
import tempfile
from pathlib import Path

source = Path(sys.argv[1]).resolve(strict=True)
ticket = Path(__file__).parent
toolchain = Path("/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin")
environment = dict(os.environ, SDKROOT="/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk")

with (source.parent / "🧪️tests/🔣️.csv").open() as file, sqlite3.connect(":memory:") as database:
    for row in csv.DictReader(file):
        measured, fallback = database.execute(
            """WITH endpoint(bytes) AS (SELECT length(CAST(:component || '/session/broker.sock' AS BLOB)))
               SELECT bytes, :platform = 'unix' AND bytes >= 100 FROM endpoint""",
            {"component": row["character"] * int(row["count"]), "platform": row["platform"]},
        ).fetchone()
        assert measured == int(row["endpoint_bytes"]) and fallback == (row["fallback"] == "true"), row
        print(row["platform"], measured, "short root" if fallback else "native temporary root")

with tempfile.TemporaryDirectory(prefix="sr-", dir=ticket / "🗑️generated") as scratch:
    root = Path(scratch)
    wrapper = root / "probe.rs"
    wrapper.write_text(f"#[path = {json.dumps(str(source), ensure_ascii=False)}]\nmod temporary;\n")
    binary = root / "probe"
    subprocess.run(
        [toolchain / "bin/rustc", "--edition=2021", "--test", "-Clinker=/usr/bin/clang", wrapper, "-o", binary],
        env=environment,
        check=True,
    )
    subprocess.run([binary, "--nocapture"], check=True)
