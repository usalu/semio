# Hub Component Lock Audit

The Flow, Playbook and Procedural component manifests all name the same workspace and `🌎️hub/Cargo.lock`. A locked offline workspace resolver through the Flow component (`20261217T001804068Z-7387-9brg4r`) found a stale lock. The corresponding offline workspace update (`20261217T001827599Z-9682-bu3se0`) added five internal 0.1.0 packages and reported 256 other dependencies unchanged; a WFC package appeared between the first check and the update. A final locked offline resolver (`20261217T001852478Z-11442-nz2jk2`) passed with zero packages to lock. No build was run.
