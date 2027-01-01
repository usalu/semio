#!/bin/zsh
# zsh new-sync.zsh check | lay | look | back     (first-mac-by-hand.md)
emulate -L zsh
setopt no_unset pipe_fail

# ---- every path and every command, each with its override ----
HERE=${0:A:h}
REAL_ENTRY="/Users/ueli/Library/Application Support/semio/fleet/entry"
REAL_WORKTREE=/Users/ueli/Documents/semio
REAL_STORE=/Users/Shared/semio-store
REAL_LABEL=tech.semio.fleet.replica
ENTRY=${NEW_SYNC_ENTRY:-$REAL_ENTRY}
WORKTREE=${NEW_SYNC_WORKTREE:-$REAL_WORKTREE}
STORE=${NEW_SYNC_STORE:-$REAL_STORE}
LABEL=${NEW_SYNC_LABEL:-$REAL_LABEL}
LAUNCHCTL=${NEW_SYNC_LAUNCHCTL:-launchctl}
PGREP=${NEW_SYNC_PGREP:-pgrep}
PS=${NEW_SYNC_PS:-ps}
PLIST=${NEW_SYNC_PLIST:-/Users/ueli/Library/LaunchAgents/$LABEL.plist}
SERVICE_LOG=${NEW_SYNC_LOG:-/Users/ueli/Library/Logs/semio-fleet-replica.log}
STOP_WAIT=${NEW_SYNC_STOP_WAIT:-60}
START_WAIT=${NEW_SYNC_START_WAIT:-300}
SETTLE=${NEW_SYNC_SETTLE:-30}
MEMORY_LIMIT_KB=5000000
NEEDED_KB=10485760
# the two programs the Macs run today: sum of the program, then its digest (both read from the store, 1 January 2027)
KNOWN_NOW="fb1d489bee6b1ff43b9af8d6533f8103549c396a83b92c89f23950efc9ef9ce7:e13d499a7060d1da740774c27e1b2a0114eadde899567bc6aecf284eaca4b527 b39454b64376090b24a88978446bf9127c9fbf0cead60279c4c986d41c90d6af:8c3af72fb2f5f6ef410463117b620f0206767c38b6978132433497c21094fdf6"
KNOWN=(${=NEW_SYNC_KNOWN:-$KNOWN_NOW})

NEW=$HERE/repo
SUMFILE=$HERE/sum.txt
HOSTFILE=$HERE/host.txt
RUNLOG=$HERE/new-sync.log
NATIVE=$ENTRY/native
SWITCH=$WORKTREE/.cache/f/sync.json
BOOT=$WORKTREE/.cache/f/boot
MODE=${1:-}
UID_NOW=$(id -u)
PROBLEMS=0

stamp() { date -u +%Y-%m-%dT%H:%M:%SZ }
note() { print -r -- "$(stamp) $MODE $*" >> $RUNLOG }
say() { print -r -- "$*"; note "$*" }
ok() { say "ok    $1 / $2" }
bad() { say "STOP: $1 / $2"; (( PROBLEMS += 1 )) }
sum_of() { local line; line=$(shasum -a 256 -- "$1" 2>/dev/null) || return 1; print -r -- ${line%% *} }
text_of() { [[ -r $1 ]] && print -r -- "$(tr -d '[:space:]' < $1)" }
known_digest() { local pair; for pair in $KNOWN; do [[ ${pair%%:*} == $1 ]] && { print -r -- ${pair##*:}; return 0 }; done; return 1 }
json() { python3 -I -c '
import json,sys
try:
    v=json.load(open(sys.argv[1],encoding="utf-8"))
    for k in sys.argv[2].split("."): v=v[k]
except Exception: sys.exit(1)
if v is None: sys.exit(1)
print(str(v).lower() if isinstance(v,bool) else v)' "$1" "$2" 2>/dev/null }

# 0 found (prints the pids), 1 none, 2 cannot tell
daemon_pids() {
  local pattern out rc
  pattern=$(print -r -- "$NATIVE/repo replica run" | sed 's/[][\.*^$+?(){}|]/\\&/g')
  out=$($PGREP -f -- "$pattern" 2>/dev/null); rc=$?
  (( rc == 0 )) && { print -r -- ${out//$'\n'/ }; return 0 }
  (( rc == 1 )) && return 1
  return 2
}
loaded() { $=LAUNCHCTL print gui/$UID_NOW/$LABEL >/dev/null 2>&1 }
origin() { json $WORKTREE/.cache/f/machine.json originId }

guard() {
  if [[ ${NEW_SYNC_SCRATCH:-} == 1 ]]; then
    local name
    for name in NEW_SYNC_ENTRY NEW_SYNC_WORKTREE NEW_SYNC_STORE NEW_SYNC_LABEL NEW_SYNC_LAUNCHCTL NEW_SYNC_PLIST NEW_SYNC_LOG; do
      [[ -n ${(P)name:-} ]] || { print -r -- "STOP: scratch needs $name / der Probelauf braucht $name"; exit 2 }
    done
    if [[ ${ENTRY:A} == ${REAL_ENTRY:A}* || ${WORKTREE:A} == ${REAL_WORKTREE:A}* || ${STORE:A} == ${REAL_STORE:A}* || $LABEL == $REAL_LABEL || ${LAUNCHCTL:t} == launchctl ]]; then
      print -r -- "STOP: scratch names a real folder, label or launchctl / der Probelauf nennt einen echten Ordner, Dienst oder launchctl"; exit 2
    fi
    return 0
  fi
  local wanted; wanted=$(text_of $HOSTFILE)
  [[ -n $wanted ]] || { print -r -- "STOP: host.txt is missing beside this script / host.txt fehlt neben diesem Skript"; exit 2 }
  [[ $wanted == $(origin) || $wanted == $(hostname -s) ]] && return 0
  print -r -- "STOP: this is not $wanted but $(origin) ($(hostname -s)) / dies ist nicht $wanted"
  exit 2
}

# the code of this worktree as the program itself sums it (native_digest); the program asks the store for a build under this name
live_digest() { python3 -I -c '
import hashlib,os,sys
t=sys.argv[1]
skip={"\U0001f9ea\ufe0ftests","\U0001f9eb\ufe0ffixtures","target","node_modules","\U0001f5d1\ufe0fgenerated",".cache",".git"}
foreign={"\U0001f4cb\ufe0fproject.json","\U0001f4cb\ufe0fbuild-owners.json","\U0001f512\ufe0fdependencies.json","package.json"}
found=[n for n in ("Cargo.toml","Cargo.lock","rust-toolchain.toml",".cargo/config.toml") if os.path.isfile(os.path.join(t,n))]
def walk(p):
    for e in os.scandir(os.path.join(t,p)):
        n=e.name
        if n in skip: continue
        if e.is_dir(follow_symlinks=False): walk(p+"/"+n)
        elif e.is_file(follow_symlinks=False) and (n.endswith(".rs") or n=="Cargo.toml" or n.endswith(".json") and n not in foreign and not n.startswith("tsconfig")): found.append(p+"/"+n)
walk("\U0001f9f0\ufe0fframework")
h=hashlib.sha256()
for p in sorted(found,key=lambda s:s.encode()):
    with open(os.path.join(t,p),"rb") as f: d=f.read()
    h.update((p+"\0"+str(len(d))+"\0").encode()); h.update(d)
print(h.hexdigest())' "$1" 2>/dev/null }

# a Mac program in the store under an awaited name would be laid over ours
check_waited_name() {
  local attest=$STORE/v1/origins/$(origin)/attest.json live pending name seal
  [[ -d $STORE/v1/bootstrap/code ]] || { bad "the store's code folder cannot be read" "der Code-Ordner im Store ist nicht lesbar"; return }
  say "      summing the code of this Mac, may take a minute / der Code dieses Macs wird summiert"
  live=$(live_digest $WORKTREE) || { bad "the code of this Mac cannot be summed" "der Code dieses Macs laesst sich nicht summieren"; return }
  pending=$(json $attest pending.code) || pending=
  local -aU names
  names=($live $pending)
  for name in $names; do
    seal=$STORE/v1/bootstrap/code/$name/sealed.json
    if [[ ! -e $seal ]]; then ok "no program in the store under the awaited name ${name[1,12]}" "kein Programm im Store unter dem erwarteten Namen"
    elif python3 -I -c '
import json,sys
s=json.load(open(sys.argv[1],encoding="utf-8"))
sys.exit(1 if any(f["path"].startswith("bin/repo-darwin-") for f in s["files"]) else 0)' $seal 2>/dev/null; then ok "the store's ${name[1,12]} holds no Mac program" "der Store hat unter diesem Namen kein Mac-Programm"
    else bad "the store holds a Mac program under the awaited name ${name[1,12]} (or its seal is unreadable): it would replace the new one" "der Store hat unter dem erwarteten Namen ein Mac-Programm (oder das Siegel ist unlesbar): es wuerde das neue ersetzen"
    fi
  done
}

# a sound sealed copy of the program with the sum $1 in the store: then the program sends from its first minute
sealed_copy() { python3 -I -c '
import hashlib,json,sys
root,sum=sys.argv[1],sys.argv[2]
name="bin/repo-darwin-aarch64"
s=json.load(open(root+"/sealed.json",encoding="utf-8"))
h=hashlib.sha256(open(root+"/files/"+name,"rb").read()).hexdigest()
sys.exit(0 if h==sum and any(f["path"]==name and f["sha256"]==sum for f in s["files"]) else 1)' $STORE/v1/bootstrap/code/$1 $1 2>/dev/null }

# the script daemon runs instead of the program (the boot program says so in state.json), started at or after $1 (milliseconds)
script_daemon() {
  local since
  [[ $(json $ENTRY/state.json child.native) == false ]] || return 1
  since=$(json $ENTRY/state.json child.startedMs) || return 1
  (( since >= $1 ))
}

self_check() {
  local room out rc
  room=$(mktemp -d "${TMPDIR:-/tmp}/new-sync.XXXXXX") || return 1
  cp -- $NEW $room/repo && chmod 755 $room/repo || { rm -rf -- $room; return 1 }
  out=$(cd $room && env -u SEMIO_FLEET_ENTRY -u SEMIO_FLEET_ENTRY_DIR -u SEMIO_FLEET_BOOT_ROOT SEMIO_LANGUAGE=en ./repo replica self-check 2>>$RUNLOG); rc=$?
  rm -rf -- $room
  note "self-check rc=$rc ${out[-600,-1]}"
  (( rc == 0 )) && print -r -- $out | grep '^{' | tail -n 1 | python3 -I -c 'import json,sys; sys.exit(0 if json.loads(sys.stdin.read()).get("ok") is True else 1)' 2>/dev/null
}

do_check() {
  PROBLEMS=0
  local wanted new current digest before pair free order done_order
  python3 -I -c 'import json' 2>/dev/null || { bad "python3 does not run" "python3 laeuft nicht"; return 1 }
  [[ -f $NATIVE/repo && -f $NATIVE/repo.digest && -f $ENTRY/entry.json && -w $NATIVE ]] && ok "the program folder is there and writable" "der Programmordner ist da und beschreibbar" || bad "the program folder is not as expected: $NATIVE" "der Programmordner ist nicht wie erwartet"
  [[ ${HERE:A} != ${WORKTREE:A}/* ]] && ok "this folder is outside the shared tree" "dieser Ordner liegt ausserhalb des geteilten Baums" || bad "this folder lies inside the shared tree" "dieser Ordner liegt im geteilten Baum"
  wanted=$(text_of $SUMFILE); new=$(sum_of $NEW) || new=
  current=$(sum_of $NATIVE/repo) || current=
  say "      new file / neue Datei: ${new:-missing}"
  say "      running program / heutiges Programm: ${current:-missing}"
  for pair in $KNOWN; do say "      known for repo.before / bekannt fuer repo.before: ${pair%%:*}"; done
  [[ $wanted =~ '^[0-9a-f]{64}$' && $new == $wanted ]] && ok "the new file has the sum of sum.txt" "die neue Datei hat die Summe aus sum.txt" || bad "the new file does not have the sum of sum.txt" "die neue Datei hat nicht die Summe aus sum.txt"
  digest=$(known_digest ${current:-none}) && [[ $(text_of $NATIVE/repo.digest) == $digest ]] && ok "today's program is one of the two known ones" "das heutige Programm ist eines der zwei bekannten" || bad "today's program or its digest is not a known one" "das heutige Programm oder sein Digest ist nicht bekannt"
  if [[ -e $NATIVE/repo.before ]]; then
    before=$(sum_of $NATIVE/repo.before)
    [[ $before == $current ]] && ok "a repo.before is there and equals today's program" "ein repo.before ist da und gleicht dem heutigen Programm" || bad "a repo.before is there and differs: ${before}" "ein repo.before ist da und weicht ab"
  fi
  [[ $new == $wanted && -n $new ]] && { say "      self-test of the new file, may take minutes / Selbsttest der neuen Datei, kann Minuten dauern"; self_check && ok "the new file passes its self-test" "die neue Datei besteht ihren Selbsttest" || bad "the new file fails its self-test (if macOS blocked it, do not override)" "die neue Datei besteht den Selbsttest nicht (sperrt macOS sie, nichts umgehen)" }
  if [[ -n $new ]] && sealed_copy $new; then ok "a sealed copy of the new program is in the store: it sends from the first minute" "eine versiegelte Kopie liegt im Store: es sendet ab der ersten Minute"
  else say "      no sealed copy in the store: the new program only receives for about 12 minutes / keine versiegelte Kopie im Store: das neue Programm empfaengt etwa 12 Minuten nur"; fi
  [[ ! -e $BOOT/rebaseline.json ]] && ok "no open reset" "kein offener Reset" || bad "a reset is open (rebaseline.json)" "ein Reset ist offen"
  [[ ! -e $NATIVE/build.json ]] && ok "this Mac builds nothing itself (no build.json)" "dieser Mac baut nicht selbst" || bad "there is a native/build.json" "es gibt ein native/build.json"
  [[ $(text_of $ENTRY/engine) != script ]] && ok "the native program is not switched off" "das native Programm ist nicht abgeschaltet" || bad "the engine file says script" "die Datei engine sagt script"
  if [[ ! -e $SWITCH || $(json $SWITCH enabled) == true ]]; then ok "the sync is on" "der Sync ist an"; else bad "the sync is switched off (sync.json)" "der Sync ist ausgeschaltet"; fi
  order=$(json $STORE/v1/origins/$(origin)/supervisor-restart.json sequence) || order=
  done_order=$(json $STORE/v1/origins/$(origin)/supervisor-outcome.json sequence) || done_order=
  [[ -z $order || $order == $done_order ]] && ok "no standing order of the boot stage" "kein offener Auftrag an die Boot-Stufe" || bad "an order of the boot stage is open ($order)" "ein Auftrag an die Boot-Stufe ist offen"
  check_waited_name
  free=$(df -k $WORKTREE 2>/dev/null | awk 'NR==2{print $4}')
  (( ${free:-0} >= NEEDED_KB )) && ok "at least 10 GB free" "mindestens 10 GB frei" || bad "less than 10 GB free" "weniger als 10 GB frei"
  [[ -f $PLIST ]] && loaded && ok "the service is loaded" "der Dienst ist geladen" || bad "the service is not loaded or its plist is missing" "der Dienst ist nicht geladen oder seine plist fehlt"
  daemon_pids >/dev/null && ok "the sync program runs" "das Sync-Programm laeuft" || bad "no running sync program seen" "kein laufendes Sync-Programm gesehen"
  say "      NOT seen by this script: the go, the secured list of unsent files, the paused healers, that the new source is not on live, that nobody writes here."
  say "      NICHT vom Skript geprueft: das Los, die gesicherte Liste, die Pause der Heiler, dass der neue Quelltext nicht auf live ist, dass hier niemand schreibt."
  if (( PROBLEMS )); then say "RESULT: $PROBLEMS STOP, do not lay / $PROBLEMS STOP, nicht hinlegen"; return 1; fi
  say "RESULT: all ok / alles ok"
}

confirm() {
  local answer=
  print -r -- "$1"
  print -r -- "  $2"
  print -rn -- "yes? "
  read -r answer || answer=
  note "answer: $answer"
  [[ $answer == yes ]] || { say "Nothing done / Nichts getan"; exit 1 }
}

stop_service() {
  local waited=0 rc
  $=LAUNCHCTL bootout gui/$UID_NOW/$LABEL >>$RUNLOG 2>&1
  note "bootout rc=$?"
  while true; do
    daemon_pids >/dev/null; rc=$?
    (( rc == 1 )) && ! loaded && return 0
    (( waited >= STOP_WAIT )) && return 1
    sleep 1; (( waited += 1 ))
  done
}

start_service() {
  local try=0 waited=0 first now begun=$(( $(date +%s) * 1000 ))
  while ! loaded; do
    $=LAUNCHCTL bootstrap gui/$UID_NOW $PLIST >>$RUNLOG 2>&1
    note "bootstrap rc=$?"
    loaded && break
    (( ++try >= 12 )) && return 1
    sleep 5
  done
  $=LAUNCHCTL kickstart gui/$UID_NOW/$LABEL >>$RUNLOG 2>&1
  note "kickstart rc=$?"
  say "      waiting for the program (up to $START_WAIT s) / warte auf das Programm"
  while ! first=$(daemon_pids); do
    script_daemon $begun && { say "the script daemon started instead of the program / der Skript-Daemon startete statt des Programms"; return 1 }
    (( waited >= START_WAIT )) && return 1
    sleep 2; (( waited += 2 ))
  done
  sleep $SETTLE
  script_daemon $begun && { say "the script daemon started instead of the program / der Skript-Daemon startete statt des Programms"; return 1 }
  now=$(daemon_pids) && [[ $now == $first ]]
}

sync_off() {
  mkdir -p -- ${SWITCH:h} && print -rn -- '{"version":1,"enabled":false,"intent":"deliberate"}' > $SWITCH.new-sync && mv -f -- $SWITCH.new-sync $SWITCH && [[ $(json $SWITCH enabled) == false ]]
}

# copies $1 over $2 by a fresh file, only if the copy has the sum $3
place() {
  cp -- $1 $2.next && chmod 755 $2.next && [[ $(sum_of $2.next) == $3 ]] && mv -f -- $2.next $2 && [[ $(sum_of $2) == $3 ]]
}
place_digest() { print -rn -- $1 > $NATIVE/repo.digest.next && mv -f -- $NATIVE/repo.digest.next $NATIVE/repo.digest && [[ $(text_of $NATIVE/repo.digest) == $1 ]] }

restore_old() {
  local before digest
  before=$(sum_of $NATIVE/repo.before) && digest=$(known_digest $before) && [[ $(text_of $NATIVE/repo.digest.before) == $digest ]] || return 1
  place $NATIVE/repo.before $NATIVE/repo $before && place_digest $digest
}

STARTED_NEW=0
rollback() {
  trap 'note "signal ignored"' INT TERM HUP
  say "FAILED: $1 / FEHLGESCHLAGEN: $2"
  say "Putting the old program back / Das alte Programm kommt zurueck"
  if (( STARTED_NEW )); then
    sync_off && say "The new program may have run, so the sync is now OFF / Das neue Programm lief vielleicht, darum ist der Sync jetzt AUS" || say "STOP: the sync could NOT be switched off / der Sync liess sich NICHT ausschalten"
    stop_service || { say "STOP: the program does not end. Nothing more is changed. Tell the coordinating session NOW. / Das Programm endet nicht. Nichts weiter wird geaendert. SOFORT melden."; exit 3 }
  fi
  note "BACK $(stamp)"
  restore_old && say "old file is back (sum checked) / alte Datei ist zurueck (Summe geprueft)" || say "STOP: the old file could NOT be put back, see the appendix / die alte Datei liess sich NICHT zuruecklegen, siehe Anhang"
  start_service && say "the service runs again / der Dienst laeuft wieder" || say "STOP: the service does NOT run, see the appendix / der Dienst laeuft NICHT, siehe Anhang"
  say "Tell the coordinating session now, send new-sync.log / Jetzt der koordinierenden Sitzung melden, new-sync.log schicken"
  exit 3
}

do_lay() {
  do_check || exit 1
  confirm "Do you have the go, the secured list, the paused healers, and does nobody write here? Then the sync program of THIS Mac is replaced." "Hast du das Los, die gesicherte Liste, die Pause der Heiler, und schreibt hier niemand? Dann wird das Sync-Programm DIESES Macs ersetzt."
  local new current
  new=$(text_of $SUMFILE); current=$(sum_of $NATIVE/repo)
  if [[ ! -e $NATIVE/repo.before ]]; then
    place $NATIVE/repo $NATIVE/repo.before $current || { say "STOP: the old file could not be kept; nothing changed / die alte Datei liess sich nicht behalten; nichts geaendert"; exit 1 }
  fi
  cp -- $NATIVE/repo.digest $NATIVE/repo.digest.before && [[ $(sum_of $NATIVE/repo.before) == $current && $(text_of $NATIVE/repo.digest.before) == $(known_digest $current) ]] || { say "STOP: the kept old file does not compare; nothing changed / die behaltene alte Datei stimmt nicht; nichts geaendert"; exit 1 }
  say "kept: repo.before, sum checked / behalten: repo.before, Summe geprueft"
  PROBLEMS=0; check_waited_name; (( PROBLEMS )) && exit 1
  trap 'rollback "interrupted" "unterbrochen"' INT TERM HUP
  say "stopping the service / halte den Dienst an"
  stop_service || rollback "the program did not end within $STOP_WAIT s" "das Programm endete nicht in $STOP_WAIT s"
  say "stopped / angehalten"
  place $NEW $NATIVE/repo $new || rollback "the new file is not in place by its sum" "die neue Datei liegt nicht mit ihrer Summe da"
  say "new file in place, sum checked / neue Datei liegt, Summe geprueft"
  place_digest $new || rollback "the digest file does not hold the program's sum" "die Digest-Datei enthaelt nicht die Summe des Programms"
  say "digest file holds the program's sum / Digest-Datei enthaelt die Summe des Programms"
  note "LAID $(stamp)"
  local early=0
  sealed_copy $new && { early=1; note "SEALED-BEFOREHAND $(stamp)" }
  STARTED_NEW=1
  start_service || rollback "the new program does not run steadily" "das neue Programm laeuft nicht stabil"
  [[ $(sum_of $NATIVE/repo) == $new ]] || rollback "the program file changed by itself" "die Programmdatei hat sich von selbst geaendert"
  trap - INT TERM HUP
  if (( early )); then
    say "RESULT: the new program runs. It should send at once. In 2 minutes: zsh new-sync.zsh look"
    say "ERGEBNIS: das neue Programm laeuft. Es sollte sofort senden. In 2 Minuten: zsh new-sync.zsh look"
  else
    say "RESULT: the new program runs. It only receives for about 12 minutes. Now: zsh new-sync.zsh look"
    say "ERGEBNIS: das neue Programm laeuft. Etwa 12 Minuten empfaengt es nur. Jetzt: zsh new-sync.zsh look"
  fi
}

do_look() {
  PROBLEMS=0
  local current new wanted laid pids pid rc which ground attest list held rss since starts matter switched_off=0 seal_state age
  wanted=$(text_of $SUMFILE); current=$(sum_of $NATIVE/repo) || current=
  laid=$(grep -E ' lay LAID ' $RUNLOG 2>/dev/null | tail -n 1 | awk '{print $NF}')
  if [[ $current == $wanted ]]; then which="NEW / NEU"; elif known_digest ${current:-none} >/dev/null; then which="OLD / ALT"; else which="UNKNOWN / UNBEKANNT"; bad "the installed program is unknown" "das installierte Programm ist unbekannt"; fi
  say "program / Programm: $which ${current[1,12]}, digest $(text_of $NATIVE/repo.digest | cut -c1-12)"
  [[ $current == $wanted && $(text_of $NATIVE/repo.digest) != $wanted ]] && bad "repo.digest is not the program's sum" "repo.digest ist nicht die Summe des Programms"
  if [[ -n $laid && $current != $wanted ]] && ! grep -q ' back BACK ' $RUNLOG; then bad "the new program was laid and is gone" "das neue Programm wurde hingelegt und ist weg"; fi
  pids=$(daemon_pids); rc=$?
  if (( rc == 0 )); then
    pid=${pids%% *}
    since=$($PS -o lstart= -p $pid 2>/dev/null)
    rss=$($PS -o rss= -p $pid 2>/dev/null | tr -d ' ')
    say "daemon: the program (native) / das Programm"
    say "runs since / laeuft seit: ${since:-unknown} (pid $pid)"
    say "memory / Speicher: ${rss:-unknown} KB"
    (( ${rss:-0} > MEMORY_LIMIT_KB )) && bad "memory over 5 GB" "Speicher ueber 5 GB"
    [[ $pids == *' '* ]] && bad "more than one sync program runs" "mehr als ein Sync-Programm laeuft"
  elif (( rc == 1 )) && script_daemon 0; then bad "the SCRIPT daemon runs, not the program" "der SKRIPT-Daemon laeuft, nicht das Programm"
  elif (( rc == 1 )); then bad "no sync program runs" "kein Sync-Programm laeuft"
  else bad "cannot tell whether a program runs" "nicht erkennbar, ob ein Programm laeuft"
  fi
  if [[ -e $SWITCH && $(json $SWITCH enabled) != true ]]; then switched_off=1; say "sync switch / Sync-Schalter: OFF / AUS"; else say "sync switch / Sync-Schalter: on / an"; fi
  attest=$STORE/v1/origins/$(origin)/attest.json
  ground=$(json $attest publishGround) || ground=unknown
  age=$(json $attest wallMs) && age=$(( $(date +%s) - age / 1000 )) || age=unknown
  say "sends / sendet: $ground (ok = yes/ja, unsealed = only receives/nur Empfang); $age s old/alt"
  seal_state=no
  grep -qs -- "\"sha256\":\"$current\"" $STORE/v1/bootstrap/code/*/sealed.json(N) /dev/null && seal_state=yes
  say "sealed in the store / im Store versiegelt: $seal_state"
  list=$BOOT/first-start.json
  if [[ -r $list ]]; then
    held=$(python3 -I -c 'import json,sys; print(len(json.loads(json.load(open(sys.argv[1],encoding="utf-8"))["body"])["rows"]))' $list 2>/dev/null) || held=unreadable
    say "files on the held list / Dateien auf der Rueckhalteliste: $held"
    [[ $held == unreadable ]] && bad "the held list cannot be read" "die Rueckhalteliste ist nicht lesbar"
  else
    say "no held list / keine Rueckhalteliste"
    [[ $current == $wanted ]] && bad "the new program has written no held list" "das neue Programm hat keine Rueckhalteliste geschrieben"
  fi
  grep -qs '"first-start-lost"' $WORKTREE/.cache/f/health.json && bad "the program says its held list is lost (it then sends nothing)" "das Programm meldet die Liste als verloren (es sendet dann nichts)"
  if [[ -n $laid && -r $SERVICE_LOG ]]; then
    matter=$(grep -hE 'Replica daemon of|only receives|sealed as a fallback|is published to the store|holds the seal of this binary|script daemon|Sealing or publishing the code failed|Staging the native binary|is staged|self-check' $SERVICE_LOG.1(N) $SERVICE_LOG | awk -v from=${laid%Z} '$1 >= from')
    say "log lines since the laying / Log-Zeilen seit dem Hinlegen:"
    print -r -- "$matter" | tail -n 8 | sed -E 's/^([^ ]+) .*"en":"([^"]*)".*/  \1 \2/' | cut -c1-160 | tee -a $RUNLOG
    starts=$(print -r -- "$matter" | grep -cE 'Replica daemon of .* started on')
    say "starts since the laying / Starts seit dem Hinlegen: $starts"
    if [[ $current == $wanted ]]; then
      (( starts > 1 )) && bad "a second start" "ein zweiter Start"
      [[ $matter == *'script daemon'* ]] && bad "the log says the script daemon runs" "das Log sagt, der Skript-Daemon laeuft"
    fi
    if [[ $current == $wanted && $ground != ok ]] && grep -q " lay SEALED-BEFOREHAND ${laid[1,16]}" $RUNLOG && (( $(date +%s) - $(date -j -u -f %Y-%m-%dT%H:%M:%SZ $laid +%s) > 120 )); then bad "a sealed copy was there, but 2 minutes after the laying it does not send" "eine versiegelte Kopie war da, aber nach 2 Minuten sendet es nicht"; fi
    if [[ $current == $wanted && $ground == unsealed ]] && (( $(date +%s) - $(date -j -u -f %Y-%m-%dT%H:%M:%SZ $laid +%s) > 1200 )); then bad "still only receiving 20 minutes after the laying" "20 Minuten nach dem Hinlegen immer noch nur Empfang"; fi
  fi
  if [[ $current == $wanted && $switched_off == 1 ]]; then bad "the sync is switched off" "der Sync ist ausgeschaltet"; fi
  if (( PROBLEMS )); then say "RESULT: NOT as it should be ($PROBLEMS) / NICHT wie es sein soll"; return 1; fi
  if [[ $current == $wanted && $ground != ok ]]; then say "RESULT: all as it should be so far; not sending yet, look again in a few minutes / bisher alles wie es soll; sendet noch nicht, in ein paar Minuten wieder nachsehen"
  elif (( switched_off )); then say "RESULT: as after going back: old program, sync stays OFF / wie nach dem Zurueckgehen: altes Programm, Sync bleibt AUS"
  else say "RESULT: all as it should be / alles wie es soll"; fi
}

do_back() {
  confirm "Go back: the sync of this Mac is switched OFF and the old program is put back." "Zurueck: der Sync dieses Macs wird AUSgeschaltet und das alte Programm zurueckgelegt."
  sync_off || { say "STOP: the sync could not be switched off; nothing else changed. Tell now. / Der Sync liess sich nicht ausschalten; sonst nichts geaendert. Sofort melden."; exit 3 }
  say "sync is OFF, checked / Sync ist AUS, geprueft"
  local before
  before=$(sum_of $NATIVE/repo.before) && known_digest $before >/dev/null && [[ $(text_of $NATIVE/repo.digest.before) == $(known_digest $before) ]] || { say "STOP: no good repo.before; the program is left as it is, the sync stays OFF. Tell now. / Kein gutes repo.before; Programm bleibt, Sync bleibt AUS. Sofort melden."; exit 3 }
  trap 'note "signal ignored"' INT TERM HUP
  stop_service || { say "STOP: the program does not end; the file is left, the sync stays OFF. Tell now. / Das Programm endet nicht; Datei bleibt, Sync bleibt AUS. Sofort melden."; exit 3 }
  say "stopped / angehalten"
  restore_old || { say "STOP: the old file could not be put back, see the appendix; sync is OFF / alte Datei liess sich nicht zuruecklegen, siehe Anhang; Sync ist AUS"; exit 3 }
  say "old file is back, sum checked / alte Datei ist zurueck, Summe geprueft"
  start_service || { say "STOP: the service does not run steadily, see the appendix; sync is OFF / der Dienst laeuft nicht stabil, siehe Anhang; Sync ist AUS"; exit 3 }
  note "BACK $(stamp)"
  say "RESULT: the old program runs, the sync stays OFF. Tell the coordinating session now; only they say when it goes on."
  say "ERGEBNIS: das alte Programm laeuft, der Sync bleibt AUS. Jetzt der koordinierenden Sitzung melden; nur sie sagt, wann er wieder angeht."
}

case $MODE in
  check|lay|look|back) guard; note "begin host=$(hostname -s) entry=$ENTRY worktree=$WORKTREE store=$STORE label=$LABEL"; do_$MODE; rc=$?; note "end rc=$rc"; exit $rc ;;
  *) print -r -- "zsh new-sync.zsh check | lay | look | back"; exit 2 ;;
esac
