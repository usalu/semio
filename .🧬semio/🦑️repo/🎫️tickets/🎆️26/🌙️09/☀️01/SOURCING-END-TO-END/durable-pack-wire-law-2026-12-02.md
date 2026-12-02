# Durable Pack Wire Law

The companion test target has extensive stale Store and retirement APIs, including the removed replay methods and outdated receiving and retirement traits. Its failures are independent of the authored snapshot Pack view. The isolated view test and its unavailable direct import were removed from that suite.

The existing durable-group wire unit target now exercises the shared production DurablePackOutputV1 view path with the authored DurableUnboundOneItemOutcomeV1 type. It compares the exact bounded output with that type's authored Pack encoder for empty and binary snapshot payloads, using the existing portable anchor fixture. No dependency or lockfile changes were needed. Test compilation and execution await the coordinated run.
