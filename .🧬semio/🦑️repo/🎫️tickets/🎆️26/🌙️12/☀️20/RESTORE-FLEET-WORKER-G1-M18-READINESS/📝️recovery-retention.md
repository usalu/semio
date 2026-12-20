# Recovery Retention

The current emergency collector can remove old lost-and-found rounds below its disk floor without checking whether their contents have been reconciled. The ticket guard opens each recovery directory and refreshes the set every 30 seconds; PID 49365 held 475 directories with no failures. An independent lsof inspection confirmed 475 directory descriptors. The current collector parser includes numeric descriptors and its holder predicate recognizes paths equal to a recovery directory. This protection lasts only while that process and host remain running; a durable retention fix is still required.

At the latest replica status the daemon was running and the skipped-item total was 10,685; a later parsed status showed 12,229 incoming items, so the checkout had not yet converged. The abbreviated readiness message is insufficient to establish a successful native setup.
