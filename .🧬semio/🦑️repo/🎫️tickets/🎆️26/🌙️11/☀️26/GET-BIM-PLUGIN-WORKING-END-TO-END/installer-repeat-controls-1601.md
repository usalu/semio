# Installer Repeat Controls

Read-only inspection of readiness policy on 2026-12-10: `readyDecideV1` adopts an in-flight stage before checking yield; a fresh stale stage yields while a detected release build is active, observes a real human setup or another readiness lease, and may defer for an older foreground request subject to its aging bound. These are automatic conditions, not a confirmed operator switch to suppress future installs. No documented safe control was established that leaves the gateway and existing build running. Do not fabricate a human marker or start a competing build.

Readiness selects the first stage whose recorded digest differs from its current stage digest. Failure backoff applies only to the same digest; a changed digest is a new cause and can retry immediately. The native-source input includes declared Rust sources, manifests, locks and embedded data. This explains how source-cut changes can retrigger readiness even when the eventual binary payload is equal; equality of payload alone does not establish equal readiness inputs. The existing `readiness-install-flight-routing.md` documents the seed/native guard and result-authority gaps. This is a policy interpretation, not proof of the current three runs’ identities or their triggering processes.

No process, gateway, policy, or production source was changed.
