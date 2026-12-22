"""🍎️ Register the pending Play release with the macOS user service manager."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import plistlib
import runpy
import re
import stat
import subprocess
import tempfile

LABEL = "tech.semio.worker.play-release"
COMMAND_LABEL = LABEL + ".command"
LAUNCHCTL = "/bin/launchctl"


def validated_native_frontend(home, identity):
    if not re.fullmatch(r"[0-9a-f]{64}", identity):
        raise ValueError("A full native frontend generation ID is required")
    base = home / ".local/share/semio/repo/g"
    directory = base / identity
    if directory.is_symlink() or not directory.is_dir():
        raise ValueError("The installed native generation is not a directory")
    def regular(name):
        path = directory / name
        if not stat.S_ISREG(path.lstat().st_mode):
            raise ValueError("The installed native generation contains an unsafe file")
        return path
    try:
        pair = json.loads(regular("pair.json").read_bytes())
        frontend, release = regular("repo"), regular("release-source.json")
        if set(pair) != {"version", "platform", "frontend", "release"} or pair["version"] != 1 or pair["platform"] != "darwin":
            raise ValueError("The installed native pair is invalid")
        for path, key in ((frontend, "frontend"), (release, "release")):
            expected = pair[key]
            if not isinstance(expected, str) or not re.fullmatch(r"[0-9a-f]{64}", expected):
                raise ValueError("The installed native pair digest is invalid")
            with path.open("rb") as stream:
                if hashlib.file_digest(stream, "sha256").hexdigest() != expected:
                    raise ValueError("The installed native pair digest does not match")
        if not os.access(frontend, os.X_OK):
            raise ValueError("The installed native frontend is not executable")
        return frontend, pair["frontend"], pair["release"]
    except (OSError, KeyError, TypeError, json.JSONDecodeError) as error:
        raise ValueError("The installed native pair cannot be verified") from error


def register(root, ticket, home, reuse_snapshot=False, local_setup=False, native_frontend_id=None):
    if not (root / "AGENTS.md").is_file() or not ticket.is_relative_to(root):
        raise ValueError("Run from the Play job's repository checkout")
    identity = home / ".local/share/semio/launcher/bin/repo"
    with identity.open("rb") as launcher:
        digest = hashlib.file_digest(launcher, "sha256").hexdigest()
    tag = hashlib.sha256(os.fsencode(root)).hexdigest()[:12]
    consent = home / "Library/Application Support/semio/access" / tag / "launcher.json"
    if json.loads(consent.read_bytes()).get("sha256") != digest:
        raise ValueError("Repo launcher consent does not match the installed launcher")
    logs = ticket / "🗑️generated" / "release-job"
    logs.mkdir(mode=0o700, parents=True, exist_ok=True)
    repo = home / ".local/bin/repo"
    config = {
        "Label": LABEL,
        "ProgramArguments": [str(identity), "tools", "exec", "--light", "python", "--",
                             str(ticket / "start-release-job.py"), str(ticket / "release-job.py"), str(logs), str(repo), "--launchd-command"],
        "WorkingDirectory": str(root), "RunAtLoad": True, "KeepAlive": False, "ProcessType": "Standard",
        "EnvironmentVariables": {"SEMIO_LANGUAGE": "en", "SEMIO_WORKSPACE_ROOT": str(root), "SEMIO_OFFLOAD": "never",
                                 "SEMIO_ACTIVE_TICKET_DIR": str(ticket), "SEMIO_HOST_CAPACITY_PRIORITY": "interactive",
                                 "SEMIO_SOURCE_SNAPSHOT_FRESH": "1", "SEMIO_REPO_BINARY": str(repo),
                                 "PATH": str(repo.parent) + ":/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin"},
        "StandardOutPath": str(logs / "launchd-consented.log"), "StandardErrorPath": str(logs / "launchd-consented.log"),
    }
    if reuse_snapshot:
        config["EnvironmentVariables"]["SEMIO_SOURCE_SNAPSHOT_REUSE"] = "last"
    argv = runpy.run_path(str(ticket / "release_recipe.py"))["release_argv"](repo)
    native_log = str(logs / "launchd-native.log")
    command = {**config, "Label": COMMAND_LABEL, "RunAtLoad": False,
               "ProgramArguments": [str(identity), str(ticket / "exec-release-command.ts"), *argv],
               "StandardOutPath": native_log, "StandardErrorPath": native_log}
    if local_setup:
        command = other_fleet_setup_policy(command)
    if native_frontend_id is not None:
        _frontend, frontend_digest, release_digest = validated_native_frontend(home, native_frontend_id)
        command = {**command, "EnvironmentVariables": {**command["EnvironmentVariables"],
                   "SEMIO_RELEASE_FRONTEND_ID": native_frontend_id,
                   "SEMIO_RELEASE_FRONTEND_SHA256": frontend_digest,
                   "SEMIO_RELEASE_SOURCE_SHA256": release_digest}}
    previous = {**config, "ProgramArguments": config["ProgramArguments"][:-1]}
    alternate_setup = other_fleet_setup_policy(command)
    alternatives = (other_snapshot_policy(command), alternate_setup, other_snapshot_policy(alternate_setup))
    if native_frontend_id is not None:
        unpinned = without_frontend_pin(command)
        other_setup = other_fleet_setup_policy(unpinned)
        alternatives += (unpinned, other_snapshot_policy(unpinned), other_setup, other_snapshot_policy(other_setup))
    install_job(home, command, alternatives)
    print(install_job(home, config, (previous, other_snapshot_policy(config), other_snapshot_policy(previous))))


def without_frontend_pin(config):
    environment = dict(config["EnvironmentVariables"])
    for name in ("SEMIO_RELEASE_FRONTEND_ID", "SEMIO_RELEASE_FRONTEND_SHA256", "SEMIO_RELEASE_SOURCE_SHA256"):
        environment.pop(name, None)
    return {**config, "EnvironmentVariables": environment}


def other_snapshot_policy(config):
    environment = dict(config["EnvironmentVariables"])
    if environment.pop("SEMIO_SOURCE_SNAPSHOT_REUSE", None) is None:
        environment["SEMIO_SOURCE_SNAPSHOT_REUSE"] = "last"
    return {**config, "EnvironmentVariables": environment}


def other_fleet_setup_policy(config):
    environment = dict(config["EnvironmentVariables"])
    if environment.pop("SEMIO_FLEET_FETCH", None) is None:
        environment["SEMIO_FLEET_FETCH"] = "off"
    return {**config, "EnvironmentVariables": environment}


def install_job(home, config, previous=()):
    label = config["Label"]
    path = home / "Library/LaunchAgents" / (label + ".plist")
    path.parent.mkdir(parents=True, exist_ok=True)
    domain = f"gui/{os.getuid()}"
    target = f"{domain}/{label}"
    status = subprocess.run([LAUNCHCTL, "print", target], capture_output=True, text=True)
    original = path.read_bytes() if path.exists() else None
    present = plistlib.loads(original) if original else None
    if present != config:
        if present is not None and present not in previous:
            raise ValueError("The installed launch agent belongs to a different configuration")
        if status.returncode == 0:
            if "\tstate = not running\n" not in status.stdout:
                raise ValueError("Only a stopped managed release service can be replaced")
            subprocess.run([LAUNCHCTL, "bootout", target], check=True)
        descriptor, temporary = tempfile.mkstemp(prefix=label + ".", dir=path.parent)
        try:
            with os.fdopen(descriptor, "wb") as stream:
                plistlib.dump(config, stream)
                stream.flush()
                os.fsync(stream.fileno())
            subprocess.run(["/usr/bin/plutil", "-lint", temporary], check=True)
            if original is None:
                os.link(temporary, path)
            else:
                if path.read_bytes() != original:
                    raise ValueError("The installed launch agent changed during replacement")
                os.replace(temporary, path)
        finally:
            Path(temporary).unlink(missing_ok=True)
        status = subprocess.run([LAUNCHCTL, "print", target], capture_output=True)
    if status.returncode != 0:
        subprocess.run([LAUNCHCTL, "bootstrap", domain, str(path)], check=True)
    return target


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--reuse-snapshot", action="store_true", help="Use the last verified snapshot for this retry")
    parser.add_argument("--local-setup", action="store_true", help="Build setup tools locally when fleet fetch cannot serve them")
    parser.add_argument("--native-frontend-id", help="Use this verified installed native frontend generation for the release command")
    options = parser.parse_args()
    register(Path.cwd().resolve(), Path(__file__).resolve().parent, Path.home(), options.reuse_snapshot, options.local_setup, options.native_frontend_id)
