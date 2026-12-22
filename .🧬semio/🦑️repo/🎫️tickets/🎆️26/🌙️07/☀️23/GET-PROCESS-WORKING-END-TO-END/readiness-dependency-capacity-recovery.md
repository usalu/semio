# Readiness Dependency Capacity Recovery

The worker readiness owner imported a missing dependency-capacity module. Its paired local schema was missing too. Both files were recovered byte for byte from agreeing g1-m02 and g1-m21: module SHA-256 `bb7f513d0f116ec9d5ce4332f8b8b1901429fd2ed284b9811b59ed81e2dd7cb8`, schema SHA-256 `6d5ab347ffb5f081f82b9a6d7a8be521ce737d457a89a5f37579ec6ccb578aad`. All direct relative imports exist and the three runtime exports match the existing consumer.

Focused Bun run `20261220T162652823Z-88196-n6x5x3` imported the owner and checked fresh versus stale/future capacity observations, quota fit, absent observation and invalid relative root. Real worker promotion and physical volume reads remain for the foreground run.
