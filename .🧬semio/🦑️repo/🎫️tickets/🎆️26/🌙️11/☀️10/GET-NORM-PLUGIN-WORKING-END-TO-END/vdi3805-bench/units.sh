. ./build.sh >/dev/null
t3(){ $RC --edition 2021 -A warnings --test --crate-name $1 -o out/$1 -L $O $=X --extern semio_framework_async_macros=$O/libsemio_framework_async_macros.dylib ${@:3} $2 2>&1 | grep -E '^error|-->' -A4 | head -40; }
t3 u_model model.rs; t3 u_checks "$I/⚖️checks/🦀️.rs" $=M; t3 u_ev "$I/🧰️check-evidence/📦️packages/🦀️rust/🦀️.rs" $=M $=K; t3 u_sheet "$I/🧱️sheet-checks/📦️packages/🦀️rust/🦀️.rs" $=M $=K $=E
