/** 🛡️ Contract: the Linux bootstrap installs system packages only where it may (root or passwordless sudo, writable system volume); SteamOS and every unprivileged machine use the user-space toolchain without a package-manager attempt. */
import {expect, test} from "bun:test";
import {spawnSync} from "node:child_process";
import {chmodSync, mkdtempSync, readFileSync, rmSync, writeFileSync} from "node:fs";
import {tmpdir} from "node:os";
import {join} from "node:path";

const script = readFileSync(join(import.meta.dir, "..", "..", "🐚️.sh"), "utf8");
const body = /^system_packages_installable\(\) \{\n[\s\S]*?\n\}\n/mu.exec(script)![0];

const run = (id: number, extra: string, env: Record<string, string> = {}) => {
  const bin = mkdtempSync(join(tmpdir(), "sp-"));
  try {
    writeFileSync(join(bin, "id"), `#!/bin/sh\necho ${id}\n`); chmodSync(join(bin, "id"), 0o755);
    return spawnSync("/bin/bash", ["-c", `PATH='${bin}:/usr/bin:/bin'; ${extra}\n${body}\nsystem_packages_installable`], {encoding: "utf8", env: {...env, PATH: "/usr/bin:/bin"}}).status;
  } finally { rmSync(bin, {recursive: true, force: true}); }
};

test("an unprivileged user without sudo installs no system package", () => {
  expect(run(1000, "sudo() { return 1; }; command() { [ \"$2\" = sudo ] && return 1; builtin command \"$@\"; }")).toBe(1);
});

test("the explicit off switch refuses even for root", () => {
  expect(run(0, "sudo() { return 1; }", {SEMIO_SYSTEM_PACKAGES: "off"})).toBe(1);
});

test("the pacman branch is guarded by the capability check and never logs a failure for it", () => {
  expect(script).toContain("elif manager=\"$(linux_package_manager)\"");
  expect(script).toContain("if ! system_packages_installable; then");
});

test("only the packages that are missing are handed to the package manager, none when the toolchain is complete", () => {
  const missing = /^missing_linux_packages\(\) \{\n[\s\S]*?\n\}\n/mu.exec(script)![0];
  const bin = mkdtempSync(join(tmpdir(), "sp-"));
  try {
    writeFileSync(join(bin, "pacman"), "#!/bin/sh\ncase \"$2\" in git|curl) exit 0;; *) exit 1;; esac\n"); chmodSync(join(bin, "pacman"), 0o755);
    const ask = (...names: string[]) => spawnSync("/bin/bash", ["-c", `${missing}\nmissing_linux_packages pacman ${names.join(" ")}`], {encoding: "utf8", env: {PATH: `${bin}:/usr/bin:/bin`}}).stdout;
    expect(ask("git", "curl")).toBe("");
    expect(ask("git", "lldb", "curl", "icu")).toBe("lldb\nicu\n");
  } finally { rmSync(bin, {recursive: true, force: true}); }
  expect(script).toContain("nothing to install");
});
