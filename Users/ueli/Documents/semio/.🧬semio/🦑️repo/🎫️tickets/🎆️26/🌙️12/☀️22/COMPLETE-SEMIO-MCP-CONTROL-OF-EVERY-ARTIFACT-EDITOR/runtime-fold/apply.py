#!/usr/bin/env python3
"""🧺️ (v2) The cold history fold funds exactly the demand its retirement owner names. Usage: apply.py live|gateway|copy [--check]."""
import os, sys

ROOT = "/Users/ueli/Documents/semio"
if len(sys.argv) not in (2, 3) or sys.argv[1] not in ("live", "gateway", "copy") or sys.argv[2:] not in ([], ["--check"]):
    sys.exit("usage: apply.py live|gateway|copy [--check]")
BASE = {"live": ROOT, "copy": ROOT + "/.cache/native-mcp/src", "gateway": ROOT + "/.cache/native-mcp/gateway-src"}[sys.argv[1]]
PATH = os.path.join(BASE, "🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/📜️history/🧬️schema/🦀️.rs")
OLD_STOCK = "let mut wallet = AuthoringWallet::new(stock, 1 << 24);"
# v2: a wallet of u128::MAX work overflows when the invocation reply is added to it, and then admits no quote at all
V1_STOCK = "let mut wallet = AuthoringWallet::new(stock, u128::MAX);"
NEW_STOCK = "let mut wallet = AuthoringWallet::self_funded();"
STOCK_LINE = "        let stock = RetainedCloneGrant { maximum_items: usize::MAX, maximum_copy_bytes: usize::MAX, maximum_capacity_bytes: usize::MAX, maximum_release_bytes: usize::MAX, maximum_depth: usize::MAX };\n"
OLD_QUOTE = """                let body = retirement.next_copy_byte_demand().map_err(quote)?.max(4096);
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: body, maximum_capacity_bytes: retirement.next_capacity_byte_demand(body).map_err(quote)?, maximum_release_bytes: retirement.next_release_byte_demand().map_err(quote)?, maximum_depth: retirement.next_depth_demand().map_err(quote)? };
                let done = wallet.run_invoked(grant, 1 << 16, |effect| retirement.step(grant.maximum_copy_bytes,effect))"""
NEW_QUOTE = """                let mut body = 4096;
                let demand = loop { let demand = retirement.next_demand(body).map_err(quote)?; if demand.copy_bytes <= body { break demand } body = demand.copy_bytes; };
                let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: body, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
                let work = retirement.next_computational_work(body).map_err(quote)?.max(1 << 16);
                let done = wallet.run_invoked(grant, work, |effect| retirement.step(grant.maximum_copy_bytes,effect))"""
text = open(PATH, encoding="utf-8").read()
if sys.argv[2:]:
    print("version", "v2" if NEW_QUOTE in text and NEW_STOCK in text else "v1" if NEW_QUOTE in text else "none", sys.argv[1])
    sys.exit(0)
text = text.replace(V1_STOCK, NEW_STOCK)
for old, new in ((OLD_STOCK, NEW_STOCK), (OLD_QUOTE, NEW_QUOTE)):
    if new not in text:
        if text.count(old) != 1:
            sys.exit(f"anchor {text.count(old)}x: {old[:80]!r}")
        text = text.replace(old, new)
text = text.replace(STOCK_LINE, "")
open(PATH, "w", encoding="utf-8").write(text)
print("ok", sys.argv[1])
