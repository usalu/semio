cd /Users/ueli/Documents/semio || exit 1
export SEMIO_REPO_SELF_REINSTALL=off
T="$PWD/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END"; F="$T/🗑️generated/fixtures/timing"
until case "$(cat "$T/🗑️generated/cargo/lock/name" 2>/dev/null)" in *pdf-slim*) true;; *) false;; esac; do sleep 20; done
SEMIO_PDF_OPEN_REPORT="$T/🗑️generated/lg" SEMIO_PDF_OPEN_FILE="$F/small.pdf:$F/long.pdf:$F/images.pdf" CARGO_GATE_PRIORITY=3 sh "$T/cargo-gate.sh" lg-open test --lib --no-fail-fast --manifest-path "$HOME/.l/3f08/lg/c/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/Cargo.toml" -p semio-s-artifact-stdio-pdf-pdf17-natural-route-tests -- an_open_reports_accumulators --nocapture
