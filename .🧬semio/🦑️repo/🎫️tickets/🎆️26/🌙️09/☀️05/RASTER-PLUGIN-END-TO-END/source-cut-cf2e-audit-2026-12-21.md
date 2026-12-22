# Source cut cf2e audit

Canonical `raster-react-0251.log` captured `/Users/ueli/.l/o/3f08/c/cf2e77fef7e4` with digest `cf2e77fef7e41b36cb5fdd3339f566419af43860e9bb85f7a7a3da86c413f71c`. Run `20261221T025542650Z-50354-zf8sf6` verified all eight patch files against the expected `🗑️generated/raster-producer-capture-0131.json` hashes.

The StdIO mesh import and export Cargo manifests in this cut retain respective default features `[dwg]` and `[dwg, png]`; however, their three DWG dependency entries each lack `optional = true`. This confirms the live precheck regression was captured. The cut and live Hub lock both hash to `e0cc9cff0de736b5f9d7f2544118b9675c6e3bc7b8fab1e7733c61d35da61e7a`. The capture warning persists: Hub Cargo.lock could not be settled offline because `semio-s-artifact-stdio-semio-mesh-export` was unavailable in the shared registry and the build lacked network grant. The cut kept its captured lock. No source or storage was modified.
