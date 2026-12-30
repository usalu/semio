# 🔬️ Checks the console crates in one admission, then the dashboard crate; verifies the shared manifest lines and refreshes the lock before every run.
export SEMIO_LANGUAGE=en SEMIO_DEBUG_INVALID=1
T='.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️21/REPO-AS-SINGLE-CONTROL-PLANE-IN-RUST'
G="$T/🗑️generated"
P=semio-framework-repo-dashboard
run() {
  name=$1
  shift
  log="$G/check-$name.log"
  attempt=0
  while true; do
    attempt=$((attempt+1))
    python3 -I "$T/ensure-console-lines.py"
    cp Cargo.lock "$G/Cargo.lock.before-refresh"
    repo cargo --store=shared --configuration=prototype -- update --workspace --offline > "$G/split-lock.log" 2>&1
    echo "$(date +%H:%M:%S) lock refresh exit $?"
    diff "$G/Cargo.lock.before-refresh" Cargo.lock > "$G/lock-$name-$attempt.diff"
    echo "lock diff lines added $(grep -c '^>' "$G/lock-$name-$attempt.diff") removed $(grep -c '^<' "$G/lock-$name-$attempt.diff")"
    repo cargo --store=shared --configuration=prototype -- check --tests --jobs 1 --keep-going "$@" > "$log" 2>&1
    rc=$?
    echo "$(date +%H:%M:%S) $name attempt $attempt exit $rc"
    [ $rc -eq 0 ] && return 0
    if grep -qE '^error(\[E[0-9]+\])?: (unused|expected|cannot find|unresolved|mismatched|no |private|missing|the )|^error\[E' "$log"; then echo "CODE-ERROR $name"; return 1; fi
    [ $attempt -ge 8 ] && { echo "GIVE-UP $name"; return 1; }
    cp "$log" "$G/check-$name-attempt-$attempt.log"
  done
}
run console -p $P-console-host -p $P-console-projects -p $P-console-fleet -p $P-console-kernel -p $P-console-view -p $P-console-web -p $P-console-terminal || exit 1
run dashboard -p $P || exit 1
echo ALL-OK
