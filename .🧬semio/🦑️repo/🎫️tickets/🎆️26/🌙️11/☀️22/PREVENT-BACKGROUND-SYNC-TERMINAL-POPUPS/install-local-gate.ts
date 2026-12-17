#!/usr/bin/env repo
import {meshDirectoryV1, meshGateVersionOfV1, meshInstallLocalGateV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs";
import {readFileSync} from "node:fs";
import {join} from "node:path";

/** 📥️ Installs the worktree gate into this account's mesh directory through the gate's own installer (a newer installed gate is kept) and prints the installed version before and after. */
const directory = meshDirectoryV1(), version = () => meshGateVersionOfV1(readFileSync(join(directory, "mesh.mjs"), "utf8"));
const before = version(), changed = meshInstallLocalGateV1(directory);
process.stdout.write(`${JSON.stringify({directory, before, changed, after: version()})}\n`);
