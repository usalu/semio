# Graph Capacity Funding

The Play run `20261208T142913233Z-41623-puudlx` initially carried 3267 MB in its outer run grant. Its first slice used 6766 MB against that amount. The next slice was reported as funded at 6553 MB: 3267 MB from the outer run plus 3286 MB in a separate graph-plan grant, rather than 6553 MB in that graph-plan grant alone.

After the subsequent 953 MB request, graph-plan grant `JfktDnkq1oiSrPe5TQz1Gg` showed 4208 MB; together with the outer grant this accounts for 7475 MB. The difference between the requested growth and the observed grant change has not been traced. A status sample recorded 6775 MB as historical graph-plan peak and 4812 MB as then-current observation. The apparently reduced 4208 MB is therefore not evidence that the earlier combined 6553 MB commitment was revoked.

The growth waiter cleared and the slice worker exited. The run advanced to `source.served` and build-tool storage planning. The outer run then waited to rebook its 3267 MB reservation while managed MCP staging and two GC operations occupied capacity; the reported spare was 1412 MB above the floor. Leave the admitted operations and active run intact and let the normal gate rebook when capacity permits.
