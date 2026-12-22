#!/bin/sh
# Service entry shim (installed as boot.sh): every start of the boot program is watched (`StartWatch` of the entry schema): a start that writes no state.json of its own pid within SEMIO_BOOT_WATCHDOG_SECONDS (90 s) hangs and is stopped; on macOS below Documents, Desktop or Downloads that is the Files and Folders consent a launch agent start waits for, so the shim writes the phase consent-pending into state.json, notes it once, names the blocked binary and the folder that needs the consent, tries no other runtime and looks again quietly every SEMIO_BOOT_CONSENT_RECHECK_SECONDS (300 s); elsewhere the next runtime is tried and after SEMIO_BOOT_HANG_LIMIT (3) hangs in a row the phase start-hung is written and noted once and looked at again quietly every SEMIO_BOOT_HUNG_RECHECK_SECONDS (1800 s); a start that shows life ends the episode; `boot.sh start-verdict <darwin> <protected> <hangs>` prints the verdict and ends / jeder Start des Boot-Programms wird bewacht: ein Start, der innerhalb von SEMIO_BOOT_WATCHDOG_SECONDS kein state.json seiner pid schreibt, hängt und wird beendet; unter macOS unter Dokumente, Schreibtisch oder Downloads ist das die Zustimmung zu Dateien und Ordnern, auf die ein Start aus einem Launch-Agent wartet, daher schreibt das Shim die Phase consent-pending in state.json, vermerkt sie einmal, nennt die blockierte Binärdatei und den Ordner, der die Zustimmung braucht, versucht keine andere Laufzeit und schaut alle SEMIO_BOOT_CONSENT_RECHECK_SECONDS still wieder nach; sonst wird die nächste Laufzeit versucht und nach SEMIO_BOOT_HANG_LIMIT Hängern in Folge die Phase start-hung geschrieben, einmal vermerkt und alle SEMIO_BOOT_HUNG_RECHECK_SECONDS still wieder nachgeschaut; before every start it attaches the cache disk images that a reboot detached (and re-attaches those that came back read-only) (the one opener of the fixed images), because the runtime of the launcher may live inside one; on macOS a worktree below Documents, Desktop or Downloads is run by the launcher at its install location (the one identity that holds the file access consent) as soon as the daemon has proved that the launcher holds the consent (marker with the identity digest of the launcher, `identityDigestV1`: of its designated requirement when that names a certificate or anchor, so a rebuild keeps it, otherwise of its bytes; `boot.sh identity-digest <file>` prints it), never by a runtime of another path afterwards; before that proof it keeps the former order so that no dialog stops the replica; otherwise it finds a runtime for the boot program (boot.mjs, then boot.prev.mjs) and keeps trying; the attach never runs longer than `SEMIO_BOOT_ATTACH_SECONDS` (180 s), so a hung disk arbitration cannot hold the daemon back; every start of a runtime is noted in shim.txt (the mesh `status` shows its last line); it ends only when the boot program ends with 0 or 75, after 20 s of running, or on a stop signal; on macOS it also keeps the heavy local caches out of Time Machine (`tmutil addexclusion`, the sticky form that needs no root) and out of Spotlight (`.metadata_never_index`) once per start, in the background, and `boot.sh hygiene` does only that and ends (the provisioning calls it) / auf macOS hält es zudem die schweren lokalen Caches aus Time Machine (`tmutil addexclusion`, die dauerhafte Form ohne Root) und aus Spotlight (`.metadata_never_index`) heraus, einmal pro Start im Hintergrund, und `boot.sh hygiene` tut nur das und endet (die Bereitstellung ruft es auf).; before every start it restores the runtime a seed launcher was built for (the path the launcher prints with `--version`) from the user runtime cache when a partition rebirth removed it (a launcher never falls back to another runtime on a protected folder: that would raise a consent dialog nobody can answer) / vor jedem Start stellt es die Laufzeit wieder her, für die ein Seed-Starter gebaut wurde (der Pfad aus `--version`), aus dem Laufzeit-Cache des Benutzers, wenn ein Neuaufbau der Partition sie entfernte (ein Starter weicht in geschützten Ordnern nie auf eine andere Laufzeit aus: das löste einen Zustimmungsdialog aus, den niemand beantworten kann)
dir=$(cd "$(dirname "$0")" && pwd)
PATH="$HOME/.local/bin:$HOME/.bun/bin:/usr/local/bin:/opt/homebrew/bin:$PATH"
export PATH
hard=$(ulimit -Hn); want=65536; [ "$hard" = unlimited ] || [ "$hard" -ge "$want" ] || want=$hard
soft=$(ulimit -n); { [ "$soft" = unlimited ] || [ "$soft" -ge "$want" ]; } || ulimit -n "$want" 2>/dev/null || ulimit -n 10240 2>/dev/null || true
SEMIO_FLEET_ENTRY=boot
export SEMIO_FLEET_ENTRY
stopping=
child=
trap 'stopping=1; if [ -n "$child" ]; then kill -TERM "$child" 2>/dev/null; fi' TERM INT HUP
note() { printf '%s %s\n' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$1" | tee "$dir/shim.txt"; }
cached_bun() { ls -td "$HOME/Library/Caches/semio/runtimes/bun"/*/bun "${XDG_CACHE_HOME:-$HOME/.cache}/semio/runtimes/bun"/*/bun 2>/dev/null | head -1; }
launcher="${XDG_DATA_HOME:-$HOME/.local/share}/semio/launcher/bin/repo"
protected_folder() {
  case "$1" in
    "$HOME/Documents"|"$HOME/Documents/"*) echo "$HOME/Documents" ;;
    "$HOME/Desktop"|"$HOME/Desktop/"*) echo "$HOME/Desktop" ;;
    "$HOME/Downloads"|"$HOME/Downloads/"*) echo "$HOME/Downloads" ;;
    *) return 1 ;;
  esac
}
below_protected() { protected_folder "$1" >/dev/null; }
recheck_seconds() { if [ "$1" = consent-pending ]; then echo "${SEMIO_BOOT_CONSENT_RECHECK_SECONDS:-300}"; else echo "${SEMIO_BOOT_HUNG_RECHECK_SECONDS:-1800}"; fi; }
protected_worktree() { [ "$(uname -s)" = Darwin ] && below_protected "$1"; }
start_verdict() {
  if [ "$1" = 1 ] && [ "$2" = 1 ]; then echo consent-pending
  elif [ "$3" -ge "${SEMIO_BOOT_HANG_LIMIT:-3}" ]; then echo start-hung
  else echo retry; fi
}
write_state() {
  now_ms=$(( $(date +%s) * 1000 ))
  version=$(sed -n 's/.*"bootVersion"[[:space:]]*:[[:space:]]*\([0-9][0-9]*\).*/\1/p' "$dir/entry.json" 2>/dev/null | head -n 1)
  [ -n "$version" ] && [ "$version" -ge 1 ] 2>/dev/null || version=1
  reason=$(printf '%s' "$3" | sed 's/\\/\\\\/g; s/"/\\"/g')
  printf '{"version":1,"pid":%s,"startedMs":%s,"wallMs":%s,"bootVersion":%s,"phase":"%s","source":null,"digest":null,"base":null,"reason":"%s","attempts":[],"nextMs":%s,"step":null,"stepSinceMs":null,"child":null}' "$$" "$2" "$now_ms" "$version" "$1" "$reason" "$(( now_ms + $(recheck_seconds "$1") * 1000 ))" > "$dir/state.json.$$.tmp" 2>/dev/null && mv -f "$dir/state.json.$$.tmp" "$dir/state.json" 2>/dev/null || rm -f "$dir/state.json.$$.tmp"
}
park() {
  parked=$1; every=$(recheck_seconds "$1")
  case "$1" in
    consent-pending) folder=$(protected_folder "$worktree"); text="$2 $3 showed no sign of life within ${SEMIO_BOOT_WATCHDOG_SECONDS:-90} s (no state.json write): on macOS a start from a launch agent waits for the Files and Folders consent, which no restart and no other runtime can give; allow $2 access to the folder $folder in System Settings > Privacy and Security > Files and Folders (worktree $worktree); the replica waits for the consent (consent-pending), tries no other runtime and looks again every $every s / $2 $3 zeigte innerhalb von ${SEMIO_BOOT_WATCHDOG_SECONDS:-90} s kein Lebenszeichen (kein state.json geschrieben): unter macOS wartet ein Start aus einem Launch-Agent auf die Zustimmung zu Dateien und Ordnern, die kein Neustart und keine andere Laufzeit geben kann; $2 den Zugriff auf den Ordner $folder in den Systemeinstellungen > Datenschutz & Sicherheit > Dateien und Ordner erlauben (Arbeitsverzeichnis $worktree); das Replikat wartet auf die Zustimmung (consent-pending), versucht keine andere Laufzeit und schaut alle $every s wieder nach" ;;
    *) text="$hangs starts in a row showed no sign of life within ${SEMIO_BOOT_WATCHDOG_SECONDS:-90} s (no state.json write), the last $2 $3; the replica stops trying (start-hung) and looks again every $every s / $hangs Starts in Folge zeigten innerhalb von ${SEMIO_BOOT_WATCHDOG_SECONDS:-90} s kein Lebenszeichen (kein state.json geschrieben), zuletzt $2 $3; das Replikat hört auf zu versuchen (start-hung) und schaut alle $every s wieder nach" ;;
  esac
  if [ "$reported" != "$1" ]; then reported=$1; since_ms=$(( $(date +%s) * 1000 )); note "$text"; fi
  write_state "$1" "$since_ms" "$text"
}
identity_digest() {
  if [ "$(uname -s)" = Darwin ]; then
    requirement=$(codesign -d -r- "$1" 2>&1 </dev/null | sed -n 's/^[#[:space:]]*\(designated => .*[^[:space:]]\)[[:space:]]*$/\1/p' | head -n 1)
    if printf %s "$requirement" | grep -qwE 'anchor|certificate'; then printf %s "$requirement" | shasum -a 256 | cut -d' ' -f1; return 0; fi
  fi
  shasum -a 256 "$1" | cut -d' ' -f1
}
launcher_consented() {
  [ -x "$launcher" ] || return 1
  tag=$(printf %s "$1" | shasum -a 256 | cut -c1-12)
  marker="$HOME/Library/Application Support/semio/access/$tag/launcher.json"
  [ -f "$marker" ] || return 1
  sum=$(identity_digest "$launcher")
  grep -q "\"sha256\":\"$sum\"" "$marker"
}
watch_alive() {
  limit="${SEMIO_BOOT_WATCHDOG_SECONDS:-90}"; waited=0
  while [ "$waited" -lt "$limit" ]; do
    sleep 1; waited=$(( waited + 1 ))
    kill -0 "$1" 2>/dev/null || return 0
    grep -q "\"pid\":$1," "$dir/state.json" 2>/dev/null && return 0
  done
  : > "$2.dead"
  kill -TERM "$1" 2>/dev/null; sleep 3; kill -KILL "$1" 2>/dev/null
  return 0
}
run_one() {
  [ -n "$parked" ] || note "starting $1 $2 / startet $1 $2"
  started=$(date +%s)
  marker="$dir/.alive.$$"; rm -f "$marker.dead"; : > "$marker"
  "$@" &
  child=$!
  [ -z "$stopping" ] || kill -TERM "$child" 2>/dev/null
  watch_alive "$child" "$marker" &
  watcher=$!
  wait "$child"
  rc=$?
  while [ -n "$stopping" ] && kill -0 "$child" 2>/dev/null; do wait "$child"; rc=$?; done
  child=
  kill "$watcher" 2>/dev/null; wait "$watcher" 2>/dev/null
  dead=; [ -f "$marker.dead" ] && dead=1
  rm -f "$marker" "$marker.dead"
  elapsed=$(( $(date +%s) - started ))
  if [ -n "$dead" ] && [ -z "$stopping" ]; then
    tripped=1
    hangs=$(( hangs + 1 ))
    darwin=0; [ "$(uname -s)" = Darwin ] && darwin=1
    below=0; below_protected "$worktree" && below=1
    verdict=$(start_verdict "$darwin" "$below" "$hangs")
    if [ "$verdict" = retry ]; then
      parked=
      note "$1 $2 showed no sign of life within ${SEMIO_BOOT_WATCHDOG_SECONDS:-90} s (no state.json write) and was stopped, hang $hangs of ${SEMIO_BOOT_HANG_LIMIT:-3}; the next runtime is tried / $1 $2 zeigte innerhalb von ${SEMIO_BOOT_WATCHDOG_SECONDS:-90} s kein Lebenszeichen (kein state.json geschrieben) und wurde beendet, Hänger $hangs von ${SEMIO_BOOT_HANG_LIMIT:-3}; die nächste Laufzeit wird versucht"
    else
      park "$verdict" "$1" "$2"
    fi
    return 0
  fi
  hangs=0; parked=; reported=
  if [ "$rc" -eq 74 ] && [ -z "$stopping" ]; then
    lock="$worktree/.cache/f/daemon.lock"
    note "$1 $2 found the worktree or origin held by a live daemon (74): waiting for it to end, no restart loop / $1 $2 fand das Arbeitsverzeichnis oder den Ursprung von einem laufenden Daemon gehalten (74): wartet auf dessen Ende, keine Neustart-Schleife"
    waited=0
    while [ -z "$stopping" ]; do
      poll="${SEMIO_BOOT_HELD_POLL_SECONDS:-5}"
      sleep "$poll" &
      child=$!
      [ -z "$stopping" ] || kill -TERM "$child" 2>/dev/null
      wait "$child"
      child=
      waited=$(( waited + poll ))
      [ "$waited" -ge "${SEMIO_BOOT_HELD_MIN_SECONDS:-30}" ] || continue
      [ -f "$lock" ] || break
      "$1" "$2" held --worktree "$worktree" >/dev/null 2>&1 || break
    done
    [ -n "$stopping" ] && exit 143
    exec /bin/sh "$dir/boot.sh" run
  fi
  if [ "$rc" -eq 75 ] && [ -z "$stopping" ]; then
    if [ "$elapsed" -ge 20 ]; then fast=0; else fast=$(( ${SEMIO_BOOT_FAST_RESTARTS:-0} + 1 )); fi
    wait_for=$(( 1 << (fast > 5 ? 5 : fast) ))
    SEMIO_BOOT_FAST_RESTARTS=$fast; export SEMIO_BOOT_FAST_RESTARTS
    note "$1 $2 asked to be started again (75): restarting this entry in $wait_for s / $1 $2 bat um einen Neustart (75): dieser Einstieg startet in $wait_for s neu"
    sleep "$wait_for" &
    child=$!
    [ -z "$stopping" ] || kill -TERM "$child" 2>/dev/null
    wait "$child"
    child=
    [ -n "$stopping" ] && exit 143
    exec /bin/sh "$dir/boot.sh" run
  fi
  if [ -n "$stopping" ] || [ "$rc" -eq 0 ] || [ "$elapsed" -ge 20 ]; then exit "$rc"; fi
  note "$1 $2 ended with $rc after $elapsed s / $1 $2 endete mit $rc nach $elapsed s"
}
bound_alive() {
  limit="${SEMIO_BOOT_ATTACH_SECONDS:-180}"; waited=0
  while [ "$waited" -lt "$limit" ]; do
    sleep 1; waited=$(( waited + 1 ))
    kill -0 "$1" 2>/dev/null || return 0
  done
  : > "$2.slow"
  kill -TERM "$1" 2>/dev/null; sleep 3; kill -KILL "$1" 2>/dev/null
  return 0
}
opener_run() {
  limit_marker="$dir/.attach.$$"; rm -f "$limit_marker.slow"
  "$@" &
  child=$!
  [ -z "$stopping" ] || kill -TERM "$child" 2>/dev/null
  bound_alive "$child" "$limit_marker" &
  bound=$!
  wait "$child"
  rc=$?
  while [ -n "$stopping" ] && kill -0 "$child" 2>/dev/null; do wait "$child"; rc=$?; done
  child=
  kill "$bound" 2>/dev/null; wait "$bound" 2>/dev/null
  if [ -f "$limit_marker.slow" ]; then
    rm -f "$limit_marker.slow"
    note "the image opener did not finish within ${SEMIO_BOOT_ATTACH_SECONDS:-180} s and was stopped, the boot program starts without it / das Öffnen der Abbilder wurde nicht innerhalb von ${SEMIO_BOOT_ATTACH_SECONDS:-180} s fertig und wurde beendet, das Boot-Programm startet ohne es"
    return 0
  fi
  return "$rc"
}
attach_images() {
  [ "$(uname -s)" = Darwin ] && [ -n "$worktree" ] && [ -d "$worktree/.cache/b" ] || return 0
  table=$(/sbin/mount 2>/dev/null || mount 2>/dev/null)
  detached=; blind=
  if ls "$worktree/.cache/b" >/dev/null 2>&1; then
    for image in "$worktree"/.cache/b/*/fixed.dmg; do
      [ -f "$image" ] || continue
      real=$(cd "$(dirname "$image")/m" 2>/dev/null && pwd -P) || continue
      line=$(printf '%s\n' "$table" | grep -F " on $real (" | head -n 1)
      if [ -z "$line" ]; then detached=1; else case "$line" in *"read-only"*) detached=1 ;; esac; fi
    done
  else
    detached=1; blind=1
  fi
  [ -n "$detached" ] || return 0
  opener="$worktree/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🖼️fixed-images/🟨️.mjs"
  if [ -n "$blind" ]; then note "the service shell cannot list the cache images folder (file access consent of the shell), running the image opener anyway / der Ordner der Cache-Abbilder wird von der Dienst-Shell nicht aufgelistet (Dateizugriff der Shell), der Abbilder-Öffner läuft trotzdem"; fi
  if [ ! -f "$opener" ]; then note "the detached cache images stay detached: the image opener is missing at $opener / die getrennten Cache-Abbilder bleiben getrennt: der Abbilder-Öffner fehlt unter $opener"; return 0; fi
  note "attaching the detached cache images before the start / die getrennten Cache-Abbilder werden vor dem Start eingehängt"
  if protected_worktree "$worktree" && launcher_consented "$worktree"; then
    SEMIO_WORKSPACE_ROOT="$worktree"; export SEMIO_WORKSPACE_ROOT
    opener_run "$launcher" "$opener" "$worktree" && return 0
  fi
  bun=$(cached_bun)
  if [ -n "$bun" ]; then opener_run "$bun" "$opener" "$worktree" && return 0; fi
  if command -v bun >/dev/null 2>&1; then opener_run bun "$opener" "$worktree" && return 0; fi
  note "the image opener found no runtime that could attach the cache images (launcher, cached bun, bun) / der Abbilder-Öffner fand keine Laufzeit, die die Cache-Abbilder einhängen konnte (Launcher, bun im Cache, bun)"
  return 0
}
reseed_runtime() {
  [ -x "$launcher" ] || return 0
  seeded=$("$launcher" --version 2>/dev/null </dev/null | sed -n '1s/.*, seed, runtime \(.*\), root .*/\1/p')
  [ -n "$seeded" ] && [ ! -f "$seeded" ] || return 0
  digest=$(basename "$(dirname "$seeded")"); name=$(basename "$(dirname "$(dirname "$seeded")")"); file=$(basename "$seeded")
  for store in "$HOME/Library/Caches/semio/runtimes" "${XDG_CACHE_HOME:-$HOME/.cache}/semio/runtimes"; do
    cached="$store/$name/$digest"
    [ -f "$cached/$file" ] && grep -q "$digest" "$cached/.toolchain.json" 2>/dev/null || continue
    mkdir -p "$(dirname "$seeded")" 2>/dev/null || continue
    part="$seeded.part.$$"
    if { cp -c "$cached/$file" "$part" 2>/dev/null || cp "$cached/$file" "$part" 2>/dev/null; } && chmod 755 "$part" && mv -f "$part" "$seeded"; then
      note "the runtime of the launcher was missing at $seeded and was restored from $cached / die Laufzeit des Starters fehlte unter $seeded und wurde aus $cached wiederhergestellt"
      return 0
    fi
    rm -f "$part"
  done
  return 0
}
excluded_paths() { printf '%s\n' "$1/.cache" "$1/.nx" "$1/node_modules" "$1/.venv" "$1/target" "$1/.pytest_cache" "$HOME/.cache/semio" "$HOME/Library/Caches/semio"; }
hygiene() {
  [ "$(uname -s)" = Darwin ] && [ -n "$1" ] && [ -d "$1" ] || return 0
  [ -e "$1/.metadata_never_index" ] || { : > "$1/.metadata_never_index"; } 2>/dev/null || true
  excluded_paths "$1" | while IFS= read -r path; do
    [ -d "$path" ] || continue
    [ -e "$path/.metadata_never_index" ] || { : > "$path/.metadata_never_index"; } 2>/dev/null || true
    command -v tmutil >/dev/null 2>&1 || continue
    case "$(tmutil isexcluded "$path" 2>/dev/null)" in *"[Excluded]"*) continue ;; esac
    if tmutil addexclusion "$path" >/dev/null 2>&1; then printf 'excluded from Time Machine / aus Time Machine ausgeschlossen: %s\n' "$path"
    else printf 'could not exclude from Time Machine / nicht aus Time Machine auszuschließen: %s\n' "$path"; fi
  done
}
if [ "${1:-}" = hygiene ]; then hygiene "$(cat "$dir/worktree" 2>/dev/null)"; exit 0; fi
if [ "${1:-}" = identity-digest ]; then identity_digest "$2"; exit 0; fi
if [ "${1:-}" = start-verdict ]; then start_verdict "$2" "$3" "$4"; exit 0; fi
delay=2
hangs=0
parked=
reported=
hygiene_started=
while :; do
  worktree=$(cat "$dir/worktree" 2>/dev/null)
  [ -n "$hygiene_started" ] || { hygiene_started=1; hygiene "$worktree" > "$dir/hygiene.txt" 2>&1 & }
  inside=
  if [ -n "$worktree" ] && [ -d "$worktree" ] && cd "$worktree" 2>/dev/null; then inside=1; fi
  ran=
  attach_images
  reseed_runtime
  for program in "$dir/boot.mjs" "$dir/boot.prev.mjs"; do
    [ -f "$program" ] || continue
    if protected_worktree "$worktree" && launcher_consented "$worktree"; then ran=1; SEMIO_WORKSPACE_ROOT="$worktree"; export SEMIO_WORKSPACE_ROOT; tripped=; run_one "$launcher" "$program" "$@"; [ -z "$parked" ] || break; [ -n "$tripped" ] || continue; fi
    if [ -n "$inside" ] && command -v repo >/dev/null 2>&1; then ran=1; run_one repo "$program" "$@"; [ -z "$parked" ] || break; fi
    bun=$(cached_bun)
    if [ -n "$bun" ]; then ran=1; run_one "$bun" "$program" "$@"; [ -z "$parked" ] || break; fi
    if command -v bun >/dev/null 2>&1; then ran=1; run_one bun "$program" "$@"; [ -z "$parked" ] || break; fi
  done
  [ -n "$ran" ] || note "no boot program or no runtime (repo, cached bun, bun) found / kein Boot-Programm oder keine Laufzeit (repo, bun im Cache, bun) gefunden"
  if [ -n "$parked" ]; then pause=$(recheck_seconds "$parked"); else pause=$delay; fi
  sleep "$pause" &
  child=$!
  [ -z "$stopping" ] || kill -TERM "$child" 2>/dev/null
  wait "$child"
  child=
  [ -n "$stopping" ] && exit 143
  [ -n "$parked" ] || [ "$delay" -ge 60 ] || delay=$(( delay * 2 ))
done
