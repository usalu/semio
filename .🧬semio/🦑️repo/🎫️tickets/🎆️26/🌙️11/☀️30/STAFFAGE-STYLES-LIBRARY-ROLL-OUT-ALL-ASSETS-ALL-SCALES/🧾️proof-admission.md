# Proof admission during the rollout

The local graph planner temporarily requested a 7,205 MB booking against a 1,608 MB grant. While it was growing, the host accounting charged part of the planned memory before it became resident. Several 516–850 MB proof commands waited during that period even though the host reported normal pressure.

The graph lease showed inference moving from 586 to 619 units out of 619. The planner and its workspace service retained their leases. Staffage authoring continued on separate claimed chunks, and short schema and exact-coverage queries ran through the registered runtimes. The proof jobs kept their reservations and review gates.

The fleet reported zero idle workers at this checkpoint. The local agents continued with the rollout.

The interim catalog-wide volume check waited behind the individual proof jobs and was withdrawn before it started. Each chunk still requires its own volume check, and the final catalog-wide check remains part of ticket acceptance.
