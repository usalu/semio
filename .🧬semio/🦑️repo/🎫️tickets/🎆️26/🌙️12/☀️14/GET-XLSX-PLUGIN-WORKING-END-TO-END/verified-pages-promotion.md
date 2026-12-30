# Verified local Pages promotion

The browser runner and staging gate share the exact list of release lanes. The runner replaces a prior report with an incomplete report before receipt validation, saves progress per lane, and marks completion only after a final matching served receipt. The promotion gate requires the exact receipt and a successful, ordered result for every required lane. It then invokes the managed site's receipt-pinned dry run, rechecks the matrix and invokes the managed promotion.

The stale report refusal passed in `20261227T153025577Z-32537-wdhqz0`. One fully matching matrix passed validation and eight incomplete, mismatched, duplicate, missing, failed or interrupted alternatives were refused in `20261227T153902177Z-7387-2ou8lk`. These checks did not invoke the publisher or change the Pages checkout. The real gate will run after the managed build and receipt-pinned browser tests.

The gate stages files locally. The repository owner commits and pushes the Pages checkout.
