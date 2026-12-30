# Compiler unit signal diagnosis

The held actor-input Wasip2 unit ended at exit 143 without a compiler error or identified sender. SIGTERM now reports an unknown termination source in English and German rather than claiming a compiler crash. Retry classification is unchanged: only SIGKILL is transient; SIGSEGV retains the existing crash diagnosis. A neutral signal fixture and SQLite oracle first exposed the old message, then the targeted Bun tests passed 9/9 (`20261230T050752906Z-16803-7u30ye`). The active retained build lane was not changed or restarted.
