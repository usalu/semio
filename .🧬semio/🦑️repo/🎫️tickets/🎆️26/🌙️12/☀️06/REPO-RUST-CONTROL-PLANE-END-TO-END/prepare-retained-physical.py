#!/usr/bin/env python3
"""🧪 Author only the minimal Rust sources for a private paired Repo fixture."""

import json
import os
from pathlib import Path
import re
import sys


LIB = """
use std::{fs::OpenOptions, io::Write, path::PathBuf, thread, time::{Duration, Instant}};

fn marker(name: &str) -> PathBuf { PathBuf::from(@MARKS@).join(name) }

fn mark(name: &str) {
    let mut file = OpenOptions::new().append(true).create(true).open(marker(name)).unwrap();
    writeln!(file, "{}", std::process::id()).unwrap();
}

#[test]
fn left() { mark("left"); }

#[test]
fn right() { mark("right"); }

#[test]
fn hold() {
    mark("hold");
    let end = Instant::now() + Duration::from_secs(45);
    while !marker("go").is_file() {
        assert!(Instant::now() < end, "fixture did not release its retained owner");
        thread::sleep(Duration::from_millis(25));
    }
}

#[test]
fn peer() { mark("peer"); }

#[test]
fn unsolicited() { mark("unsolicited"); panic!("an unrequested retained test ran"); }
"""


def bounded(path):
    if len(str(path)) > 256 or len(os.fsencode(path)) > 256:
        raise ValueError(f"Fixture path too long: {path}")
    return path


def write_new(path, text):
    with bounded(path).open("x", encoding="utf-8", newline="\n") as out:
        out.write(text)


def main():
    scratch, origin = (Path(arg).resolve(strict=True) for arg in sys.argv[1:3])
    package = sys.argv[3]
    assert len(sys.argv) == 4 and re.fullmatch(r"[a-zA-Z0-9_][a-zA-Z0-9_-]{0,80}", package)
    assert scratch.is_dir() and origin != scratch and origin.is_relative_to(scratch)
    assert os.name == "nt" or scratch.stat().st_mode & 0o077 == 0
    assert (origin / "📋️project.json").is_file()
    assert isinstance(json.loads((origin / "package.json").read_text(encoding="utf-8"))["workspaces"], (list, dict))
    assert not any((origin / name).exists() for name in ("Cargo.toml", "Cargo.lock", "src"))
    marks = bounded(scratch / "m")
    for name in ("left", "right", "hold", "peer", "unsolicited", "go"):
        bounded(marks / name)
    source = bounded(origin / "src")
    source.mkdir(mode=0o700)
    write_new(origin / "Cargo.toml", f'[package]\nname = "{package}"\nversion = "0.1.0"\nedition = "2021"\n')
    write_new(origin / "Cargo.lock", f'version = 4\n\n[[package]]\nname = "{package}"\nversion = "0.1.0"\n')
    write_new(source / "lib.rs", LIB.lstrip().replace("@MARKS@", json.dumps(str(marks), ensure_ascii=False)))


if __name__ == "__main__":
    main()
