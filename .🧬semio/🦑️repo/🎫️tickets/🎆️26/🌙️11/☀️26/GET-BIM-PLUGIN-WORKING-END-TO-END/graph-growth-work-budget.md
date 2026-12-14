# Graph Growth Work Budget

StepContext charge_retained_item (framework job context lines 441–447) posts one work unit for an actual retained copy, allocation or release and separately accounts actual moved, born or released bytes against the retained grant. Guest-internal moves without retained effects consume work proportional to bytes moved. A retained Vec reallocation is therefore constrained by the copy and capacity/release axes independently of the 64-unit mounted work cap; indivisible growth exceeding the available copy grant cannot make progress. Its full moved bytes must be charged.

Framework PagedList (value list lines 73–75) uses 4096-byte pages and a fanout of 16, with metered reservation, indexing, append, pop and controlled page release. It avoids global Vec reallocation on graph or index append. Use its original effect APIs, not cold push; verify each actual path work, retained grant and depth quote against mounted scheduling. No build was run.
