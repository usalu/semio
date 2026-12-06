"""Verify the native Stage lock cohort with SQLite and the pinned Cargo executable."""

import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile

ticket = Path(__file__).parent
root = next(parent for parent in ticket.parents if (parent / "Cargo.toml").is_file())
lock = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🔒️lock"
generated = ticket / "🗑️generated"
cargo = Path(sys.argv[1]).resolve(strict=True)
rustc = cargo.with_name("rustc")
dependencies = generated / "entry/debug/deps"
serde_json = Path(sys.argv[2]).resolve(strict=True)

def key(value):
    return value.encode("utf-16-be")

for case in json.loads((lock / "🧪️tests/plan.json").read_bytes())["cases"]:
    with sqlite3.connect(":memory:") as sql:
        sql.executescript("""
            CREATE TABLE workspace(tree, root);
            CREATE TABLE input(tree, root, path);
            CREATE TABLE changes(kind, path);
            CREATE TABLE existing(path);
        """)
        for tree in ("live", "overlay"):
            for name, paths in case[tree].items():
                sql.execute("INSERT INTO workspace VALUES (?,?)", (tree, name))
                sql.executemany("INSERT INTO input VALUES (?,?,?)", ((tree, name, path) for path in paths))
        for kind in ("changed", "deleted"):
            sql.executemany("INSERT INTO changes VALUES (?,?)", ((kind, path) for path in case[kind]))
        sql.executemany("INSERT INTO existing VALUES (?)", ((path,) for path in case["existing"]))
        regenerate = sql.execute("""
            SELECT root FROM input JOIN changes USING (path) WHERE tree='overlay' AND kind='changed'
            UNION
            SELECT root FROM input JOIN changes USING (path) WHERE tree='live' AND kind='deleted'
              AND root IN (SELECT root FROM workspace WHERE tree='overlay')
        """)
        remove = sql.execute("""
            SELECT DISTINCT root FROM input JOIN changes USING (path)
              WHERE tree='live' AND kind='deleted'
                AND root NOT IN (SELECT root FROM workspace WHERE tree='overlay')
                AND CASE root WHEN '.' THEN 'Cargo.toml' ELSE root || '/Cargo.toml' END
                    NOT IN (SELECT path FROM existing)
        """)
        result = {
            "regenerate": sorted((row[0] for row in regenerate), key=key),
            "remove": sorted((row[0] for row in remove), key=key),
            "total": sql.execute("SELECT COUNT(DISTINCT root) FROM workspace").fetchone()[0],
        }
        assert result == case["plan"], case["name"]
        print("SQLite agrees:", case["name"], flush=True)

with tempfile.TemporaryDirectory(prefix="stage-lock-", dir=generated) as scratch:
    directory = Path(scratch)
    source = directory / "driver.rs"
    source.write_text(rf'''
#[path = "{lock / "plan.rs"}"] mod plan;
#[path = "{lock / "execution.rs"}"] mod execution;

#[test]
fn genuine_cargo_checks_and_produces_the_workspace_lock() {{
    use std::path::PathBuf;
    use std::process::Command;
    let root = PathBuf::from(std::env::var_os("STAGE_LOCK_TEST_WORKSPACE").unwrap());
    let cargo = std::env::var_os("STAGE_LOCK_TEST_CARGO").unwrap();
    let plan = plan::LockPlan {{ regenerate: vec![".".into()], remove: vec!["retired".into()], total: 2 }};
    let locks = execution::execute(&plan, &|| false, |_, _, _, argv| {{
        let output = Command::new(&cargo).args(argv).current_dir(&root).output().unwrap();
        execution::ChildResult {{ status: output.status.code(), output: String::from_utf8_lossy(&output.stderr).into_owned() }}
    }}, |path| std::fs::read(root.join(path)).map_err(|error| error.to_string()), |_, _| None).unwrap();
    assert_eq!(locks.deletes, ["retired/Cargo.lock"]);
    assert_eq!(locks.writes[0].0, "Cargo.lock");
    let bytes = std::str::from_utf8(&locks.writes[0].1).unwrap();
    assert!(bytes.contains(r#"name = "stage-test-member""#));
    assert!(bytes.contains(r#"version = "0.2.0""#));
    assert!(!bytes.contains(r#"version = "0.1.0""#));
}}
''')
    workspace = directory / "checkout"
    member = workspace / "crates/tool-membership-case"
    (member / "src").mkdir(parents=True)
    (workspace / "Cargo.toml").write_text('[workspace]\nresolver = "2"\nmembers = ["crates/tool-*"]\n')
    manifest = member / "Cargo.toml"
    manifest.write_text('[package]\nname = "stage-test-member"\nversion = "0.1.0"\nedition = "2021"\n')
    (member / "src/lib.rs").touch()
    environment = dict(os.environ, STAGE_LOCK_TEST_WORKSPACE=str(workspace), STAGE_LOCK_TEST_CARGO=str(cargo),
                       CARGO_HOME=str(directory / "cargo"), RUSTC=str(rustc))
    for key in ("RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "CARGO_BUILD_RUSTC_WRAPPER",
                "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER"):
        environment[key] = ""
    subprocess.run([str(cargo), "generate-lockfile", "--offline"], cwd=workspace, env=environment, check=True)
    manifest.write_text(manifest.read_text().replace("0.1.0", "0.2.0"))
    executable = directory / "driver"
    subprocess.run([str(rustc), "--test", "--edition=2021", "-L", f"dependency={dependencies}",
                    "--extern", f"serde_json={serde_json}", str(source), "-o", str(executable)], check=True)
    subprocess.run([str(executable)], env=environment, check=True)
