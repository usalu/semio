# Scene Raster Paged Fixtures

Scene-support raster unit fixtures now create page-backed asset samples using the existing PagedList builder, avoiding a circular dependency on the scene testkit. Partial RGBA inputs remain malformed, and the original source-byte, Arc ownership, and exact child pixel-pointer assertions are retained. The managed Rust formatter parsed the test module. The central build owns native tests.
