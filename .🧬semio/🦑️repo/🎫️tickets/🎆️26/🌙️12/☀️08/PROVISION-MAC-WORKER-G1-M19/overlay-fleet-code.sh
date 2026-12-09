#!/usr/bin/env bash
set -euo pipefail
say() { printf "[overlay] %s\n" "$*"; }
fail() { say "ERROR: $*"; exit 1; }
run_as() { "$@"; }
sha256_of() { shasum -a 256 "$1" | cut -d" " -f1; }
WORKTREE=/Users/ueli/Documents/semio; GROUP_ID=g1; PLATFORM=macos; JOINED=0; SERVER=0; FIRST_MACHINE=0; PLAN=0; ARCHIVE=""; CLEANUP_MOUNT=/Volumes/semio-store
# #region 🔎️Json
# Facts are read from JSON by walking it, never by text patterns: key order, whitespace, nesting, unknown keys and braces or quotes inside strings cannot change an answer. A new machine has only POSIX tools, so this is awk (LC_ALL=C: bytes, so emoji paths pass through and the walk stays linear); no jq, no Python. `json_flat` prints one `path<TAB>value` line per scalar (`groups[0].nfs.host`, `worktree.macos`; `\"`, `\\`, `\/` and `\u0020`..`\u007e` are decoded, other escapes stay as written), refuses malformed JSON and duplicate keys (exit 1, reason on stderr). / Fakten werden aus JSON gelesen, indem man es durchläuft, nie mit Textmustern.
JSON_FLAT_AWK='
function fail(message) { printf "json: %s at byte %d\n", message, i > "/dev/stderr"; failed = 1; exit 1 }
function child(   found) {
  if (depth == 0) return ""
  if (kind[depth] == "o") return (base[depth] == "" ? key[depth] : base[depth] "." key[depth])
  return base[depth] "[" position[depth] "]"
}
function emit(value,   found) {
  found = child()
  if (found in seen) fail("duplicate key " found)
  seen[found] = 1
  printf "%s\t%s\n", found, value
  if (depth == 0) done = 1
}
function wantsKey() { return depth > 0 && kind[depth] == "o" && expectKey[depth] }
{ text = text $0 "\n" }
END {
  size = length(text); i = 1; depth = 0; done = 0
  if (substr(text, 1, 3) == "\357\273\277") i = 4
  while (i <= size) {
    c = substr(text, i, 1)
    if (c == " " || c == "\t" || c == "\n" || c == "\r" || c == ":") { i++; continue }
    if (done) fail("text after the document")
    if (c == ",") {
      if (depth == 0) fail("comma outside a container")
      if (kind[depth] == "a") position[depth]++; else expectKey[depth] = 1
      i++; continue
    }
    if (c == "{" || c == "[") {
      if (wantsKey()) fail("key expected")
      found = child(); depth++; kind[depth] = (c == "{" ? "o" : "a"); base[depth] = found
      position[depth] = 0; key[depth] = ""; expectKey[depth] = (c == "{"); i++; continue
    }
    if (c == "}" || c == "]") {
      if (depth == 0 || (c == "}") != (kind[depth] == "o")) fail("unbalanced " c)
      depth--; if (depth == 0) done = 1
      i++; continue
    }
    if (c == "\"") {
      value = ""; closed = 0; i++
      while (i <= size) {
        c = substr(text, i, 1)
        if (c == "\"") { closed = 1; i++; break }
        if (c == "\\") {
          e = substr(text, i + 1, 1)
          if (e == "\"" || e == "\\" || e == "/") { value = value e; i += 2; continue }
          if (e == "u" && substr(text, i + 2, 2) == "00") {
            high = index("0123456789abcdef", tolower(substr(text, i + 4, 1))); low = index("0123456789abcdef", tolower(substr(text, i + 5, 1)))
            code = (high - 1) * 16 + (low - 1)
            if (high && low && code >= 32 && code < 127) { value = value sprintf("%c", code); i += 6; continue }
          }
          value = value c e
          i += 2; continue
        }
        value = value c; i++
      }
      if (!closed) fail("unterminated string")
      if (wantsKey()) { key[depth] = value; expectKey[depth] = 0 } else emit(value)
      continue
    }
    value = ""
    while (i <= size) {
      c = substr(text, i, 1)
      if (c == "," || c == "}" || c == "]" || c == " " || c == "\t" || c == "\n" || c == "\r" || c == ":" || c == "\"") break
      value = value c; i++
    }
    if (value == "") fail("unexpected character " c)
    if (wantsKey()) fail("key expected")
    emit(value)
  }
  if (!done || depth != 0) fail("incomplete document")
}
'
json_flat() { LC_ALL=C awk "$JSON_FLAT_AWK"; }
json_fact() { printf '%s\n' "$1" | JSON_KEY=$2 LC_ALL=C awk 'BEGIN { key = ENVIRON["JSON_KEY"] } { at = index($0, "\t"); if (!found && substr($0, 1, at - 1) == key) { value = substr($0, at + 1); found = 1 } } END { if (found) print value }'; }
json_group() { printf '%s\n' "$1" | JSON_KEY=$2 LC_ALL=C awk 'BEGIN { id = ENVIRON["JSON_KEY"] } { at = index($0, "\t"); name = substr($0, 1, at - 1); if (name ~ /^groups\[[0-9]+\]\.id$/ && substr($0, at + 1) == id) { count++; path = substr(name, 1, length(name) - 3) } } END { if (count == 1) print path }'; }
json_seal_files() {
  LC_ALL=C awk -v summary="$1" '
  BEGIN { FS = "\t" }
  $1 ~ /^files\[[0-9]+\]\.(path|bytes|sha256|executable)$/ {
    number = $1; sub(/^files\[/, "", number); sub(/\].*$/, "", number); index_of = number + 0
    field = $1; sub(/^files\[[0-9]+\]\./, "", field)
    value = substr($0, index($0, "\t") + 1); listed[index_of] = 1; if (index_of > last) last = index_of
    if (field == "path") path[index_of] = value; else if (field == "bytes") bytes[index_of] = value
    else if (field == "sha256") hash[index_of] = value; else execute[index_of] = value
  }
  END {
    found = 0; expected = 0
    for (n = 0; n <= last; n++) if (n in listed) {
      expected++
      if (n in path && bytes[n] ~ /^[0-9]+$/ && hash[n] ~ /^[0-9a-f][0-9a-f]*$/ && length(hash[n]) == 64 && (execute[n] == "true" || execute[n] == "false")) {
        found++; printf "%d\t%s\t%s\t%s\n", (execute[n] == "true"), bytes[n], hash[n], path[n]
      }
    }
    printf "%d %d\n", expected, found > summary
  }'
}
# #endregion 🔎️Json
# #region 🧬️Overlay
mount_store_readonly() {
  local target=$1
  if [ "$PLATFORM" = linux ] && [ "$SERVER_PLATFORM" = linux ]; then mount -t nfs4 -o ro,vers=4.2 "$NFS_SOURCE" "$target"
  elif [ "$PLATFORM" = linux ]; then mount -t nfs -o ro,vers=3,nolock "$NFS_SOURCE" "$target"
  elif [ "$SERVER_PLATFORM" = linux ]; then mount_nfs -o ro,vers=4 "$NFS_SOURCE" "$target"
  else mount_nfs -o ro,vers=3,nolocks "$NFS_SOURCE" "$target"; fi
}
overlay_safe_path() { case "$1" in ""|/*|*'\'*|*//*|.|..|./*|../*|*/.|*/..|*/./*|*/../*) return 1 ;; esac; return 0; }
overlay_problem() { OVERLAY_PROBLEM=$1; return 1; }
overlay_open_store() {
  OVERLAY_V1=""
  if [ -n "$ARCHIVE" ] && [ -d "$ARCHIVE/code" ]; then OVERLAY_V1=$(cd "$ARCHIVE/.." && pwd); return 0; fi
  if [ -z "$CLEANUP_MOUNT" ]; then
    [ "$PLATFORM" = macos ] || install_nfs_client
    CLEANUP_MOUNT=$(mktemp -d /var/tmp/semio-store.XXXXXX)
    mount_store_readonly "$CLEANUP_MOUNT" || { rmdir "$CLEANUP_MOUNT" 2>/dev/null || true; CLEANUP_MOUNT=""; return 1; }
  fi
  OVERLAY_V1=$CLEANUP_MOUNT/v1
}
overlay_digest() {
  local v1=$1 attested="" seal name created best="" newest=-1
  if [ -f "$v1/origins/$GROUP_ID-server/attest.json" ]; then attested=$(json_fact "$(json_flat < "$v1/origins/$GROUP_ID-server/attest.json" 2>/dev/null || true)" code); fi
  case $attested in *[!0-9a-f]*) attested="" ;; esac
  [ "${#attested}" = 64 ] || attested=""
  if [ -n "$attested" ] && [ -f "$v1/bootstrap/code/$attested/sealed.json" ]; then printf '%s' "$attested"; return 0; fi
  for seal in "$v1"/bootstrap/code/*/sealed.json; do
    [ -f "$seal" ] || continue
    name=$(basename "$(dirname "$seal")")
    [ "${#name}" = 64 ] || continue
    case $name in *[!0-9a-f]*) continue ;; esac
    created=$(json_fact "$(json_flat < "$seal" 2>/dev/null || true)" createdMs)
    case $created in ""|*[!0-9]*) continue ;; esac
    if [ "$created" -gt "$newest" ]; then newest=$created; best=$name; fi
  done
  printf '%s' "$best"
}
overlay_copy() {
  local attempt
  for attempt in 1 2 3 4 5; do
    cp "$1" "$2" 2>/dev/null && return 0
    sleep 1
  done
  return 1
}
overlay_stage() {
  local code=$1/bootstrap/code/$2 stage=$3 path bytes hash bit expected found
  OVERLAY_PROBLEM=""
  json_flat < "$code/sealed.json" > "$stage/seal" 2> "$stage/seal.error" || { overlay_problem "the seal is not valid JSON ($(head -n 1 "$stage/seal.error")) / das Siegel ist kein gültiges JSON"; return 1; }
  [ "$(json_fact "$(cat "$stage/seal")" version)" = 1 ] || { overlay_problem "the seal is not version 1 / das Siegel ist nicht Version 1"; return 1; }
  [ "$(json_fact "$(cat "$stage/seal")" digest)" = "$2" ] || { overlay_problem "the seal names another digest than its folder / das Siegel nennt einen anderen Digest als sein Ordner"; return 1; }
  json_seal_files "$stage/summary" < "$stage/seal" > "$stage/entries"
  read -r expected found < "$stage/summary"
  { [ "$found" = "$expected" ] && [ "$found" -gt 0 ]; } || { overlay_problem "the seal lists $expected files but $found readable ones / das Siegel nennt $expected Dateien, aber $found lesbare"; return 1; }
  : > "$stage/list"
  while IFS=$'\t' read -r bit bytes hash path; do
    overlay_safe_path "$path" || { overlay_problem "unsafe path in the seal: $path / unsicherer Pfad im Siegel: $path"; return 1; }
    mkdir -p "$(dirname "$stage/files/$path")"
    overlay_copy "$code/files/$path" "$stage/files/$path" || { overlay_problem "missing $path / fehlt $path"; return 1; }
    { [ "$(wc -c < "$stage/files/$path" | tr -d ' ')" = "$bytes" ] && [ "$(sha256_of "$stage/files/$path")" = "$hash" ]; } || { overlay_problem "changed $path / geändert $path"; return 1; }
    printf '%s %s\n' "$bit" "$path" >> "$stage/list"
  done < "$stage/entries"
}
overlay_apply_script() {
  cat <<'APPLY'
stage=$1; worktree=$2; keep=$3
replaced=0; added=0; identical=0
bit_of() { if [ "$1" = 1 ]; then printf 755; else printf 644; fi; }
while IFS= read -r line; do
  bit=${line%% *}; path=${line#* }
  source=$stage/files/$path
  target=$worktree/$path
  if [ -f "$target" ] && [ ! -L "$target" ] && cmp -s "$source" "$target"; then
    if { [ "$bit" = 1 ] && [ ! -x "$target" ]; } || { [ "$bit" != 1 ] && [ -x "$target" ]; }; then chmod "$(bit_of "$bit")" "$target" || exit 1; fi
    identical=$((identical + 1)); continue
  fi
  mkdir -p "$(dirname "$target")" || exit 1
  if [ -e "$target" ] || [ -L "$target" ]; then
    mkdir -p "$(dirname "$keep/$path")" || exit 1
    cp -pP "$target" "$keep/$path" || exit 1
    replaced=$((replaced + 1))
  else
    added=$((added + 1))
  fi
  temporary=$target.provision-code.$$
  cp "$source" "$temporary" || exit 1
  chmod "$(bit_of "$bit")" "$temporary" || { rm -f "$temporary"; exit 1; }
  mv -f "$temporary" "$target" || { rm -f "$temporary"; exit 1; }
done < "$stage/list"
printf '%s %s %s\n' "$replaced" "$added" "$identical"
APPLY
}
overlay_code() {
  local v1 digest stage keep counts replaced added identical
  if [ "$JOINED" = 1 ] || [ "$SERVER" = 1 ] || [ "$FIRST_MACHINE" = 1 ]; then
    say "fleet code: not overlaid, the replica of this machine keeps it current (joined machine, group server or first machine) / Fleet-Code: nicht überlagert, das Replikat dieser Maschine hält ihn aktuell (beigetretene Maschine, Gruppenserver oder erste Maschine)"
    return 0
  fi
  say "step 2b: fleet code of the checkout brought to the sealed code of the fleet$([ "$PLAN" = 0 ] || printf ' (also in --plan: the plan cannot run on older code)') / Fleet-Code des Checkouts auf den versiegelten Code der Flotte gebracht$([ "$PLAN" = 0 ] || printf ' (auch mit --plan: der Plan läuft nicht auf älterem Code)')"
  if ! overlay_open_store; then say "WARNING: the store could not be read, the fleet code of the checkout stays as it is / Der Store ließ sich nicht lesen, der Fleet-Code des Checkouts bleibt unverändert"; return 0; fi
  digest=$(overlay_digest "$OVERLAY_V1")
  if [ -z "$digest" ]; then say "WARNING: the store holds no sealed code, the fleet code of the checkout stays as it is / Der Store enthält keinen versiegelten Code, der Fleet-Code des Checkouts bleibt unverändert"; return 0; fi
  stage=$(mktemp -d /var/tmp/semio-overlay.XXXXXX)
  chmod 755 "$stage"
  if ! overlay_stage "$OVERLAY_V1" "$digest" "$stage"; then
    rm -rf "$stage"
    say "WARNING: the sealed code $digest is not intact ($OVERLAY_PROBLEM), the fleet code of the checkout stays as it is / Der versiegelte Code $digest ist nicht intakt, der Fleet-Code des Checkouts bleibt unverändert"
    return 0
  fi
  overlay_apply_script > "$stage/apply.sh"
  chmod -R a+rX "$stage"
  keep=$WORKTREE/.cache/f/lost/provision-code-$(date +%Y%m%d-%H%M%S)
  if ! counts=$(run_as sh "$stage/apply.sh" "$stage" "$WORKTREE" "$keep"); then
    rm -rf "$stage"
    fail "the sealed code $digest could not be copied into $WORKTREE (files kept so far: $keep) / der versiegelte Code $digest ließ sich nicht nach $WORKTREE kopieren"
  fi
  rm -rf "$stage"
  read -r replaced added identical <<< "$counts"
  say "fleet code $digest: replaced $replaced, added $added, identical $identical / Fleet-Code $digest: ersetzt $replaced, hinzugefügt $added, identisch $identical"
  if [ "$replaced" != 0 ]; then say "the replaced files are kept in $keep / die ersetzten Dateien liegen in $keep"; fi
}
# #endregion 🧬️Overlay
overlay_code
