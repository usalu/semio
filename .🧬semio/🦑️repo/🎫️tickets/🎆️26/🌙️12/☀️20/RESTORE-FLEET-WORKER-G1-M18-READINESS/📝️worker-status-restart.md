# Worker Status Service

The repository-owned worker-status `status` command reported the launchd job loaded but stopped, with no identity response. Its `start` command started the existing service, and a subsequent status probe confirmed an answering g1-m18 service and running client. The service reports that the previous installation is active. The underlying reason the earlier process stopped and whether the newer installation can be safely activated remain unverified; the replica is still catching up, so installing from the incomplete tree was deferred.
