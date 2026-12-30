# Architect catalog and mutation test units

The adjacency inference suite is mounted unchanged as the catalog's explicit integration target using public production exports. Three existing mutation law suites (general laws, kind catalog and binary codec) are mounted as one explicit integration target; the binary suite now imports ProgramMutation explicitly through its public owner. Other fixture and corpus tests remain in the original library unit. The original source files, fixtures and assertions are preserved.

Governed targeted limits pass: mutations 32/32 files, 227,866/262,144 source bytes and 3,360/4,000 active lines; catalog 3,811/4,000 active lines and 239,081/262,144 source bytes. Offline locked Architect workspace metadata exits 0. No dependency or lock edge was changed.

Native compilation and execution were not attempted while the host reported 14 running grants, 12 queued requests and negative memory headroom. The new targets still need a native run.
