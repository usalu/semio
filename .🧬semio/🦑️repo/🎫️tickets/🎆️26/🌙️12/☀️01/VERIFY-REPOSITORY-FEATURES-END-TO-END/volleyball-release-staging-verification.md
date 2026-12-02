# Volleyball Release Staging Verification

The staging validator accepted a release whose entry script or stylesheet pointed to another HTTPS origin. It treated those resources like external metadata links. The release scenario now checks both cases. JSDOM independently confirms the HTML points at the foreign origin.

Both new cases failed against the original validator. After the change, all eight staging tests passed through the site's declared Vitest config and the local Node runner. A fresh run of the full long site suite passed all 529 tests across 11 files. The validator requires local script sources and local stylesheet, module-preload and manifest links. It continues to accept the canonical HTTPS page link. Failed staging leaves the previous public export usable.

The updated staging function exported the previously built 12 MB release bundle. A recursive comparison found that all public files matched the input. The earlier Playwright suite passed ten browser journeys against those same bytes. The canonical products-store receipt remains unverified. The repository stage target was interrupted after about 40 minutes while waiting for the previous graph-service generation to finish its active slice. Its pinned source snapshot predated the validator fix, so verification needs a fresh snapshot.

The public hostname `volleyball.semio-tech.com` had no A, AAAA or CNAME answer at the latest check, and HTTPS failed to resolve. Live production acceptance remains pending.
