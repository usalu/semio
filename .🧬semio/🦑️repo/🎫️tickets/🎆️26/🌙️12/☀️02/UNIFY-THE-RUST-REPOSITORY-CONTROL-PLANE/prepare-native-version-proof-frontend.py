'''🧪 Relink the two changed Rust owners against the retained compiler dependencies.'''
import json
import os
from pathlib import Path
import subprocess
import sys

root = Path.cwd()
ticket = Path(__file__).resolve().parent
target = ticket / "🗑️generated/entry/debug"
family = next((arg.split("=", 1)[1] for arg in sys.argv if arg.startswith("--family=")), "dotnet-listed")
output = ticket / "🗑️generated" / family
fingerprints = target / ".fingerprint"
modules = root / "🧰️framework/🛍️products/🦑️repo/🔨️modules"
cli = modules / "⌨️cli"
report = modules / "📚️library/🏗️build/🧰️tool-setup/📋️report"
entry = "2010b1ff302ecd43"
binary = "7ba3e6023e1db717"


def load_unit(package, suffix, unit):
    return json.loads((fingerprints / f"{package}-{suffix}" / f"{unit}.json").read_bytes())


def link_options(unit, replaced, crate_package):
    arguments = []
    environment = {}
    for _, name, _, fingerprint in unit["deps"]:
        if name in replaced:
            arguments += ["--extern", f"{name}={replaced[name]}"]
            continue
        token = fingerprint.to_bytes(8, "little").hex()
        if name == "build_script_build":
            folders = list(fingerprints.glob(crate_package + "-*"))
            marker = "run-build-script-build-script-build"
        else:
            folders = [*fingerprints.glob(name + "-*"), *fingerprints.glob(name.replace("_", "-") + "-*")]
            marker = "lib-" + name
        directory, = {path for path in folders if (path / marker).is_file()
                      and (path / marker).read_text() == token}
        if name == "build_script_build":
            environment["OUT_DIR"] = str(target / "build" / directory.name / "out")
            continue
        suffix = directory.name.rsplit("-", 1)[-1]
        member, = [file for file in (target / "deps").glob(f"lib{name}-{suffix}.*") if file.suffix in (".rlib", ".dylib")]
        arguments += ["--extern", f"{name}={member}"]
    return arguments, environment


def compile_crate(crate, source, kind, output_name, package, unit, replaced=None):
    externs, environment = link_options(unit, replaced or {}, package)
    if source.is_relative_to(cli):
        manifest = cli / "📦️packages/🦀️rust"
    else:
        manifest = report / "📦️packages/🦀️rust"
    unit_mode = ["--test"] if kind == "test" else ["--crate-type", kind]
    command = ["repo", "--lang=en", "tools", "exec", "--light", "rustc", "--",
               "--edition=2021", "--crate-name", crate, *unit_mode,
               "-C", "debuginfo=0", "-C", f"metadata={family}", "-L", f"dependency={target / 'deps'}",
               "-L", f"dependency={output}",
               *externs, str(source), "-o", str(output_name)]
    completed = subprocess.run(command, cwd=root, env={**os.environ, **environment, "CARGO_PKG_VERSION": "0.1.0",
                                                       "CARGO_MANIFEST_DIR": str(manifest)})
    if completed.returncode:
        raise SystemExit(completed.returncode)


def main():
    output.mkdir(parents=True, exist_ok=True)
    report_package = "semio-framework-repo-tool-report"
    report_name = "semio_framework_repo_tool_report"
    report_unit = load_unit(report_package, "318ec3b18a6cfb95", f"lib-{report_name}")
    report_rlib = output / f"lib{report_name}.rlib"
    if "--laws-only" in sys.argv:
        compile_crate(report_name, report / "🦀️.rs", "test", output / "laws", report_package, report_unit)
        return
    if not {"--link-only", "--reuse-report", "--print-laws-only"}.intersection(sys.argv):
        compile_crate(report_name, report / "🦀️.rs", "rlib", report_rlib, report_package, report_unit)

    cli_package = "semio-framework-repo-cli"
    cli_name = "semio_framework_repo_cli"
    cli_unit = load_unit(cli_package, entry, f"lib-{cli_name}")
    if "--print-laws-only" in sys.argv:
        source = root / "🧰️framework/🛍️products/📓️print/🔨️modules/🖨️tectonic-template-compilation/🔧️toolchain/custody.rs"
        compile_crate("print_custody", source, "test", output / "print-laws", cli_package, cli_unit)
        return
    cli_rlib = output / f"lib{cli_name}.rlib"
    replacements = {report_name: report_rlib}
    if "--link-only" not in sys.argv:
        compile_crate(cli_name, cli / "🦀️.rs", "rlib", cli_rlib, cli_package, cli_unit, replacements)
    bin_unit = load_unit(cli_package, binary, "bin-repo")
    compile_crate("repo", cli / "🚪️entrypoint/🦀️.rs", "bin", output / "repo", cli_package, bin_unit,
                  {**replacements, cli_name: cli_rlib})


if __name__ == "__main__":
    main()
