# Linux Scheduler Ticket Birth Proof

The actual authored scheduler queue module passed in a disconnected aarch64 Linux guest under the ordinary 1024 MiB host admission and a 768 MiB virtual machine. The ticket harness directly includes the physical product module; only unrelated parent policy, physical-lock and pause types are stubbed. The tested `own_start` and `ticket_owner` implementations are the real authored functions.

With Alpine 3.22 procps-ng 4.0.4-r3 and its libraries, independent `ps -o lstart= -p PID` reported `Sat Dec  5 21:48:30 2026` for the process and its separate live child. The process token returned by `own_start` matched exactly. `ticket_owner` classified both the process and the other live PID as Alive and a deliberately wrong token for that live child as Gone. Guest serial emitted `LINUX_BIRTH_PASS` and the virtualizer exited 0.

The first tiny-guest attempts returned unknown because `Command::output` could not open `/dev/null`; mounting devtmpfs fixed that fixture deficiency. This does not establish BusyBox lstart compatibility. The positive test used actual distro procps, not the BusyBox applet. It is an isolated source-module test, not a fully linked public CLI or a Windows test.

The runner fetched the Alpine main aarch64 index via HTTPS (SHA-256 `ec53c87c57b5c79b867b13fe70549c62956c719189db9765bb79015ed10500ec`) and checked each package control archive against the index and its compressed data against the control datahash. The index signature was not independently checked. Procps package SHA-256 `1cdc566a6ab1a3aa79f4827eb73cc1b55220bfb003a07b5094fda9c312236236`; test actor SHA-256 `017cb90a5d98168fec3ddb5a568f54d3fa05448ae6943ade76613fc6d0907e7b`.

Reproduction uses `linux-scheduler-birth-guest.rs` and `run-linux-scheduler-birth.py`; the latter requires a normal 1024 MiB capacity grant. Serial evidence is `🗑️generated/routes/linux-scheduler-birth-guest.log`. The private archive and guest are removed after the run; no shared guest is modified.
