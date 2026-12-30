# Fleet capacity audit

Read-only checks found no newly actionable grant. Local capacity reported −1656 MB spare and a critical enforced memory guard. Fleet worker detail showed 14 ready but degraded and zero idle, with an incomplete section. Mesh probe reached 18 peers, but reachability and read-only status do not prove build admission. `repo fleet why-not-ready` could not read the fleet store; `repo remote-execution workers` had no configured scheduler URL. No service, registration, or memory setting was changed.
