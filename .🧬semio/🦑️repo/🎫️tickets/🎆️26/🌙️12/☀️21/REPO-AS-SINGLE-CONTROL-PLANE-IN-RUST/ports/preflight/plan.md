# Native `repo preflight`: plan

Source of truth: `📚️library/🏗️build/🩺️preflight/🟦️.ts` (`runBuildPreflightV1`). Paths below are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/`; `P` = `📚️library/🏗️build/🩺️preflight`.

## Steps of the TypeScript command, in order

The first failing step ends the command; later steps do not run.

| # | step | inputs | output | exit | Rust today | missing |
|---|---|---|---|---|---|---|
| 0 | arguments: `preflight [<path>...]`, no option | argv | `arguments` text | 2 (native launcher) | `P/🦀️.rs accepts_arguments`, `repo_cli::preflight::try_run` | nothing |
| 1 | platform has a policy row | `P/🔣️policy.json`, OS | `refused` + `platform` | 1 | `policy().platform` | wording |
| 2 | dependency patches intact | root `package.json`, scope manifests, `patches/*` | one paragraph per flawed patch (`patch-integrity/🧬️schema` texts) | 1 | none | hunk counter, scope reader |
| 3 | lock files current | every scope's `bun.lock` + manifests | one paragraph per stale scope (`lock-sync/🧬️schema` texts) | 1 | none | JSONC reader, Bun lock comparison |
| 4 | build graph laws | `git ls-files`, `📋️project.json`, `Cargo.toml`, scripts, `nx.json`, `git check-ignore`, `git status` | report on stderr; refusal when a finding blocks; a notice and continue without a git work tree | 1 | cycles, outputs and preparation evaluators (`P/🔁️graph-laws/*/🦀️.rs`) | table reader, edges, observations, report wording |
| 5 | physical facts | `.cache` path, filesystem | facts | 1 on probe error | `P/💽️physical` (space everywhere; exchange + case on Linux) | none (Windows ported 22.12.) |
| 6 | physical requirements (architecture, space, exchange, case) | facts, policy | problem lines + remedies | 1 | `diagnostics` | remedies, container detection |
| 7 | tools (`cc`, `pkg-config`, `rust`, `developer-tools`, `hdiutil`, `msvc-linker`) | environment inside `withRepositoryNativeToolchainV1` | `missing executable: <tool>` + remedies | 1 | `diagnostics(include_tools)` | the probes; the toolchain scope (see below) |
| 8 | limits on the given paths | paths | the limits report; `refused: limits` | 0/1/130 | `semio_framework_repo_limits_command::try_run` | wiring |

Success prints nothing on stdout without paths. Cancellation: 130.

Language: `SEMIO_LANGUAGE` / `--language` selects `en` or `de`; without one every line is printed in both. No default.

## The toolchain scope (step 7)

`withRepositoryNativeToolchainV1` is not an observation: it takes the tooling store, installs the pinned Rust toolchain when absent and on Windows ensures the MSVC compiler. That writes and downloads, although the operation is declared `effect: query` and its summary says "before any store is provisioned". The native port observes only. **Recommendation:** accept this; provisioning stays with `repo tools setup`. Until decided, the TypeScript path is not removed.

## What the native port cannot cover yet

- Windows: atomic/journaled exchange and case capability (step 5).
- Provisioning (step 7), by intent.

Windows is covered natively since 22.12.; preflight observes only and finds the managed toolchain.

## Parts

All five parts are in the live tree below `P` except the CLI route (`changes.patch`). Status and what was checked: `move.md`.

| part | content | where |
|---|---|---|
| 1 | graph laws over a world value | `P/🔁️graph-laws` |
| 2 | table reader, git source | `P/🔁️graph-laws/📖️read` |
| 2b | parallel untracked walk (replaces `git ls-files -o`) | `🤝️shared-worktree/🚶️walk` |
| 3 | dependency patches and locks | `P/🔒️dependencies` |
| 4 | tool probes | `P/🔭️toolchain` |
| 5 | remedies, command, route | `P/💊️remedies`, `P/⌨️command`, `changes.patch` |

## Command behaviour (part 5)

Independent steps run side by side (patches, locks, laws, physical + tools), at most 4; their results are printed in the order of the table as soon as every earlier step has answered; the first refusal cancels the rest. A first progress line is printed before any file is read; one notice a second on stderr for a step over 1 s; Ctrl-C ends git and probe children and exits 130.

## Texts


### `P/📖️texts`

| key | en | de |
|---|---|---|
| architecture | architecture {actual} is not one of {expected} | Die Architektur {actual} gehört nicht zu {expected} |
| capacity | available bytes {actual} are below required {expected} | Es sind {actual} Byte verfügbar, benötigt werden {expected} Byte |
| exchange | atomic or journaled directory swap is unsupported by the host or the workspace filesystem | Der Rechner oder das Arbeitsbereich-Dateisystem unterstützt keinen atomaren oder protokollierten Verzeichnistausch |
| case | a case-sensitive workspace filesystem is required for directory-backed partitions | Verzeichnisbasierte Partitionen benötigen ein Arbeitsbereich-Dateisystem, das Groß- und Kleinschreibung unterscheidet |
| tool | missing executable: {tool} | Programm fehlt: {tool} |
| refused | Repository preflight refused | Repository-Vorprüfung verweigert |
| arguments | Expected repo preflight [<path>...] without options | Erwartet wird repo preflight [<Pfad>...] ohne Optionen |
| platform | Platform {platform} is unsupported. No store was allocated. | Die Plattform {platform} wird nicht unterstützt. Es wurde kein Speicher belegt. |
| limits | The limits check found a finding over its limit. See the finding and fix above. | Die Grenzprüfung hat eine Überschreitung gefunden. Befund und Korrektur stehen oben. |
| observation | Native preflight observation failed | Native Vorprüfungsbeobachtung fehlgeschlagen |

### `P/💊️remedies/📖️texts`

| key | en | de |
|---|---|---|
| labels | Remedy | Abhilfe |
| exchange | The filesystem that holds the workspace cannot swap two directories in one atomic step (typical for FAT and exFAT volumes, SMB and NFS shares, FUSE, 9p or virtiofs bind mounts, and HFS+). Put the repository, or at least its .cache directory, on a local APFS, ext4, xfs, btrfs, NTFS or ReFS volume and run repo preflight again. | Das Dateisystem des Arbeitsbereichs kann zwei Verzeichnisse nicht in einem atomaren Schritt vertauschen (typisch bei FAT- und exFAT-Laufwerken, SMB- und NFS-Freigaben, FUSE, 9p- oder virtiofs-Bind-Mounts und HFS+). Lege das Repository, mindestens aber das Verzeichnis .cache, auf ein lokales APFS-, ext4-, xfs-, btrfs-, NTFS- oder ReFS-Laufwerk und führe repo preflight erneut aus. |
| exchangeContainer | Inside a devcontainer or another container, mount .cache as a named container volume (the repository's devcontainer does) instead of a bind mount from the host; bind mounts of Docker Desktop and similar tools go through a file sharing layer that has no atomic exchange. | In einem Devcontainer oder einem anderen Container muss .cache als benanntes Container-Volume eingehängt werden (der Devcontainer des Repositorys tut das), nicht als Bind-Mount vom Host; Bind-Mounts von Docker Desktop und ähnlichen Werkzeugen laufen über eine Dateifreigabe-Schicht ohne atomaren Austausch. |
| caseFolding.linux | The filesystem treats upper and lower case as the same letters (a vfat, exFAT or case-folding NTFS mount, or a bind mount from a macOS or Windows host). Use a case-sensitive local filesystem such as ext4, xfs or btrfs for the repository's .cache, or a named container volume inside a devcontainer. | Das Dateisystem behandelt Groß- und Kleinbuchstaben als gleich (ein vfat-, exFAT- oder case-folding-NTFS-Mount oder ein Bind-Mount von einem macOS- oder Windows-Host). Verwende für das .cache des Repositorys ein Dateisystem mit Groß-/Kleinschreibung wie ext4, xfs oder btrfs, im Devcontainer ein benanntes Container-Volume. |
| caseFolding.darwin | The host volume folds letter case. The managed stores normally live in case-sensitive disk images that repo creates for you, so no change is needed unless the directory backend was chosen on purpose: then place .cache on a case-sensitive APFS volume (Disk Utility, Add Volume, Format: APFS (Case-sensitive)). | Das Volume dieses Rechners ignoriert Groß-/Kleinschreibung. Die verwalteten Speicher liegen normalerweise in Disk-Images mit Groß-/Kleinschreibung, die repo selbst anlegt; eine Änderung ist nur nötig, wenn das Verzeichnis-Backend absichtlich gewählt wurde: lege .cache dann auf ein APFS-Volume mit Groß-/Kleinschreibung (Festplattendienstprogramm, Volume hinzufügen, Format: APFS (Groß-/Kleinschreibung)). |
| caseFolding.win32 | Per-directory case sensitivity is not available for this volume: it needs NTFS or ReFS, the Windows Subsystem for Linux optional feature, and an elevated command (fsutil file setCaseSensitiveInfo <directory> enable). Move the repository to a local NTFS or ReFS volume; where the feature is missing the stores fall back to fold-safe content. | Die Groß-/Kleinschreibung pro Verzeichnis ist für dieses Laufwerk nicht verfügbar: sie braucht NTFS oder ReFS, das optionale Feature Windows-Subsystem für Linux und einen Befehl mit erhöhten Rechten (fsutil file setCaseSensitiveInfo <Verzeichnis> enable). Verschiebe das Repository auf ein lokales NTFS- oder ReFS-Laufwerk; fehlt das Feature, weichen die Speicher auf faltungssicheren Inhalt aus. |
| tools.hdiutil.darwin | macOS supplies hdiutil in /usr/bin. Restore the system executable to enable image-backed storage. | macOS stellt hdiutil in /usr/bin bereit. Stelle die Systemdatei wieder her, um Image-Speicher zu verwenden. |
| tools.cc.darwin | No C compiler is on the PATH: install the command line developer tools with xcode-select --install. | Kein C-Compiler im PATH: installiere die Kommandozeilen-Entwicklerwerkzeuge mit xcode-select --install. |
| tools.cc.linux | No C compiler is on the PATH. Run the repository bootstrap (bash 🧰framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🐚️.sh setup): it installs the distribution compiler when that needs no password, and otherwise links a pinned Zig compiler into ~/.local/bin. | Kein C-Compiler im PATH. Führe das Bootstrap des Repositorys aus (bash 🧰framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🐚️.sh setup): es installiert den Compiler der Distribution, wenn dafür kein Passwort nötig ist, und verlinkt sonst einen gepinnten Zig-Compiler nach ~/.local/bin. |
| tools.pkg-config.linux | pkg-config is missing. Run the repository bootstrap (bash 🧰framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🐚️.sh setup): it installs the distribution package when that needs no password, and otherwise links a user-local pkg-config into ~/.local/bin. | pkg-config fehlt. Führe das Bootstrap des Repositorys aus (bash 🧰framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🐚️.sh setup): es installiert das Paket der Distribution, wenn dafür kein Passwort nötig ist, und verlinkt sonst ein lokales pkg-config nach ~/.local/bin. |
| tools.developer-tools.darwin | The command line developer tools are not installed: /usr/bin/cc is only a stub that opens an installer. Run xcode-select --install, accept the license (sudo xcodebuild -license accept for a full Xcode) or point DEVELOPER_DIR at an installed Xcode, then run repo preflight again. | Die Kommandozeilen-Entwicklerwerkzeuge sind nicht installiert: /usr/bin/cc ist nur ein Platzhalter, der ein Installationsprogramm öffnet. Führe xcode-select --install aus, akzeptiere die Lizenz (sudo xcodebuild -license accept bei einem vollständigen Xcode) oder setze DEVELOPER_DIR auf ein installiertes Xcode, und führe repo preflight danach erneut aus. |
| tools.msvc-linker.win32 | Run the Windows bootstrap (powershell -NoProfile -ExecutionPolicy Bypass -File 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🔵️.ps1 setup) to install the Microsoft.VisualStudio.Workload.VCTools workload using the pinned Visual Studio Build Tools installer. Then run repo preflight again. | Führe das Windows-Bootstrap aus (powershell -NoProfile -ExecutionPolicy Bypass -File 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🔵️.ps1 setup). Es installiert die Workload Microsoft.VisualStudio.Workload.VCTools mit dem festgelegten Visual Studio Build Tools-Installer. Führe danach repo preflight erneut aus. |
| tools.rust.linux | No Rust compiler or rustup was found on the PATH or in the cargo directory (CARGO_HOME/bin, else ~/.cargo/bin): run the repository bootstrap (bash 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🐚️.sh setup), which installs rustup and the pinned toolchain, then run repo tools setup all. The native core that lets Node call the system is built with it. | Weder ein Rust-Compiler noch rustup wurde im PATH oder im Cargo-Verzeichnis (CARGO_HOME/bin, sonst ~/.cargo/bin) gefunden: führe das Bootstrap des Repositorys aus (bash 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🐚️.sh setup), es installiert rustup und die gepinnte Toolchain, und danach repo tools setup all. Damit wird auch der native Kern gebaut, mit dem Node das System aufruft. |
| tools.rust.darwin | No Rust compiler or rustup was found on the PATH or in the cargo directory (CARGO_HOME/bin, else ~/.cargo/bin): run the repository bootstrap (bash 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🐚️.sh setup), which installs rustup and the pinned toolchain, then run repo tools setup all. The native core that lets Node call the system is built with it. | Weder ein Rust-Compiler noch rustup wurde im PATH oder im Cargo-Verzeichnis (CARGO_HOME/bin, sonst ~/.cargo/bin) gefunden: führe das Bootstrap des Repositorys aus (bash 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🐚️.sh setup), es installiert rustup und die gepinnte Toolchain, und danach repo tools setup all. Damit wird auch der native Kern gebaut, mit dem Node das System aufruft. |
| tools.rust.win32 | No Rust compiler or rustup was found on the PATH or in the cargo directory (CARGO_HOME/bin, else ~/.cargo/bin): run the repository bootstrap (powershell -NoProfile -ExecutionPolicy Bypass -File 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🔵️.ps1 setup), which installs rustup and the pinned toolchain, then run repo tools setup all. The native core that lets Node call the system is built with it. | Weder ein Rust-Compiler noch rustup wurde im PATH oder im Cargo-Verzeichnis (CARGO_HOME/bin, sonst ~/.cargo/bin) gefunden: führe das Bootstrap des Repositorys aus (powershell -NoProfile -ExecutionPolicy Bypass -File 🧰️framework/🛍️products/🦑️repo/🔨️modules/🔩️native/🥾️bootstrap/🔵️.ps1 setup), es installiert rustup und die gepinnte Toolchain, und danach repo tools setup all. Damit wird auch der native Kern gebaut, mit dem Node das System aufruft. |

### `P/🔁️graph-laws/📖️texts`

| key | en | de |
|---|---|---|
| labels.error | error | Fehler |
| labels.warning | warning | Warnung |
| labels.fix | Fix | Abhilfe |
| labels.declared | declared at | deklariert in |
| labels.clean | Build graph laws hold: no task cycle, narrow outputs, complete preparation steps. | Die Build-Graph-Gesetze gelten: kein Task-Zyklus, schmale Outputs, vollständige Vorbereitungsschritte. |
| labels.summary | Build graph laws: <errors> error(s), <warnings> warning(s), <blocking> blocking, <millis> ms. | Build-Graph-Gesetze: <errors> Fehler, <warnings> Warnung(en), <blocking> blockierend, <millis> ms. |
| labels.unavailable | Build graph laws skipped: this checkout is no git work tree, so the declared tables cannot be listed. | Build-Graph-Gesetze übersprungen: Dieser Checkout ist kein Git-Arbeitsverzeichnis, die deklarierten Tabellen lassen sich nicht auflisten. |
| labels.outside | Known findings in manifests you did not change (not blocking): | Bekannte Befunde in Manifesten, die du nicht geändert hast (nicht blockierend): |
| edges.dependsOn | depends on | hängt ab von |
| edges.output-feeds-input | reads output of | liest Output von |
| edges.preparation | needs preparation | braucht Vorbereitung |
| codes.cycle.detail | Task dependency cycle: <subject>. | Zyklus in den Task-Abhängigkeiten: <subject>. |
| codes.cycle.fix | Break the weakest edge of the cycle: narrow the output glob or the input glob that creates it, or drop the dependsOn entry. | Die schwächste Kante des Zyklus auflösen: den Output- oder Input-Glob, der sie erzeugt, verengen oder den dependsOn-Eintrag entfernen. |
| codes.output-overlaps-output.detail | Target <subject> and target <other> declare overlapping outputs (<path>). | Target <subject> und Target <other> deklarieren sich überlappende Outputs (<path>). |
| codes.output-overlaps-output.fix | Give every target its own output path, or let one target publish and the other depend on it. | Jedem Target einen eigenen Output-Pfad geben oder ein Target publizieren lassen und das andere davon abhängig machen. |
| codes.output-wraps-inputs.detail | Output <path> of target <subject> contains the inputs of target <other> wholesale. | Der Output <path> von Target <subject> enthält die Inputs von Target <other> vollständig. |
| codes.output-wraps-inputs.fix | Narrow the output glob to the files the target writes. | Den Output-Glob auf die Dateien verengen, die das Target schreibt. |
| codes.output-parent-of-source.detail | Output <path> of target <subject> is a parent of tracked source files. | Der Output <path> von Target <subject> ist Elternpfad von versionierten Quelldateien. |
| codes.output-parent-of-source.fix | Narrow the output glob to the generated files, or move the generated files to their own folder. | Den Output-Glob auf die erzeugten Dateien verengen oder die erzeugten Dateien in einen eigenen Ordner legen. |
| codes.output-feeds-own-input.detail | Target <subject> writes <path>, which its own inputs match. | Target <subject> schreibt <path>, das seine eigenen Inputs treffen. |
| codes.output-feeds-own-input.fix | Exclude the output from the inputs with a negated input pattern. | Den Output mit einem negierten Input-Muster aus den Inputs ausnehmen. |
| codes.preparation-script-missing.detail | Preparation step <subject> names the script <path>, which does not exist. | Der Vorbereitungsschritt <subject> nennt das Skript <path>, das nicht existiert. |
| codes.preparation-script-missing.fix | Add the script or remove the recipe from the Cargo manifest. | Das Skript anlegen oder das Rezept aus dem Cargo-Manifest entfernen. |
| codes.preparation-command-unregistered.detail | Preparation step <subject>: the script <path> registers no command of that name. | Vorbereitungsschritt <subject>: Das Skript <path> registriert keinen Befehl dieses Namens. |
| codes.preparation-command-unregistered.fix | Register the command in the script router or remove the recipe. | Den Befehl im Skript-Router registrieren oder das Rezept entfernen. |
| codes.preparation-target-missing.detail | Preparation step <subject> has no target in <path> that runs its command. | Der Vorbereitungsschritt <subject> hat in <path> kein Target, das seinen Befehl ausführt. |
| codes.preparation-target-missing.fix | Declare the target with the command and its outputs, or remove the recipe. | Das Target mit dem Befehl und seinen Outputs deklarieren oder das Rezept entfernen. |
| codes.preparation-result-undeclared.detail | Preparation step <subject> publishes no declared result: target <path> declares no outputs. | Der Vorbereitungsschritt <subject> deklariert kein Ergebnis: Target <path> deklariert keine Outputs. |
| codes.preparation-result-undeclared.fix | Declare the files the step publishes as the outputs of its target. | Die Dateien, die der Schritt publiziert, als Outputs seines Targets deklarieren. |
| codes.preparation-result-mismatch.detail | Preparation step <subject> publishes <path> instead of its declared result. | Der Vorbereitungsschritt <subject> publiziert <path> statt seines deklarierten Ergebnisses. |
| codes.preparation-result-mismatch.fix | Make the step publish exactly the declared outputs, or correct the declaration. | Den Schritt genau die deklarierten Outputs publizieren lassen oder die Deklaration korrigieren. |
| codes.manifest-unreadable.detail | The project manifest <subject> cannot be read as JSON. | Das Projekt-Manifest <subject> lässt sich nicht als JSON lesen. |
| codes.manifest-unreadable.fix | Repair the JSON syntax of the manifest. | Die JSON-Syntax des Manifests reparieren. |

### patch integrity

| key | en | de |
|---|---|---|
| invalid | The patch {patch} declared by patchedDependencies is invalid: the hunk at line {line} announces {expectedOld} old and {expectedNew} new lines but holds {foundOld} and {foundNew}. Restore the patch from a healthy copy and run the command again: it would fail the dependency installer of every worker. | Der Patch {patch}, den patchedDependencies deklariert, ist ungültig: Der Hunk in Zeile {line} kündigt {expectedOld} alte und {expectedNew} neue Zeilen an, enthält aber {foundOld} und {foundNew}. Den Patch aus einer intakten Kopie wiederherstellen und den Befehl erneut ausführen: Er ließe den Abhängigkeits-Installer jedes Workers scheitern. |
| missing | The patch {patch} declared by patchedDependencies of dependency scope {scope} does not exist. Restore the patch or remove its declaration and run the command again: it would fail the dependency installer of every worker. | Der Patch {patch}, den patchedDependencies des Abhängigkeits-Scopes {scope} deklariert, existiert nicht. Den Patch wiederherstellen oder seine Deklaration entfernen und den Befehl erneut ausführen: Er ließe den Abhängigkeits-Installer jedes Workers scheitern. |

### lock in sync

| key | en | de |
|---|---|---|
| stale | The lock file of dependency scope {scope} is out of date: Bun would refuse its frozen installation, but only after the build has waited in its queue. Changed: {changes}. Regenerate the lock, review its diff and run the command again: {command} | Die Lock-Datei des Abhängigkeits-Scopes {scope} ist veraltet: Bun würde ihre eingefrorene Installation verweigern, aber erst nachdem der Build in seiner Warteschlange gewartet hat. Geändert: {changes}. Lock neu erzeugen, den Diff prüfen und den Befehl erneut ausführen: {command} |
| refused | Bun refused the frozen installation of dependency scope {scope}: its lock file no longer matches its manifests. Static comparison: {changes}. Regenerate the lock, review its diff and run the command again: {command} | Bun hat die eingefrorene Installation des Abhängigkeits-Scopes {scope} verweigert: Die Lock-Datei passt nicht mehr zu den Manifesten. Statischer Vergleich: {changes}. Lock neu erzeugen, den Diff prüfen und den Befehl erneut ausführen: {command} |
| unexplained | no manifest difference found, a resolved package changed | kein Manifest-Unterschied gefunden, ein aufgelöstes Paket hat sich geändert |
| root | scope root | Scope-Wurzel |
| more | and {count} more | und {count} weitere |
| workspace-missing | {member} is a member the lock does not list | {member} ist ein Mitglied, das der Lock nicht führt |
| workspace-stale | {member} is listed by the lock but is no member | {member} steht im Lock, ist aber kein Mitglied |
| identity-mismatch | {member} {section} is {manifestVersion} but the lock says {lockVersion} | {member} {section} ist {manifestVersion}, der Lock sagt {lockVersion} |
| missing-in-lock | {member} declares {section} {dependency} {manifestVersion}, which the lock lacks | {member} deklariert {section} {dependency} {manifestVersion}, was dem Lock fehlt |
| stale-in-lock | {member} no longer declares {section} {dependency}, which the lock still lists | {member} deklariert {section} {dependency} nicht mehr, der Lock führt es noch |
| version-mismatch | {member} declares {section} {dependency} {manifestVersion}, the lock says {lockVersion} | {member} deklariert {section} {dependency} {manifestVersion}, der Lock sagt {lockVersion} |
| invalid-lockfile | {member} cannot be read | {member} ist nicht lesbar |
| absent | nothing | nichts |
