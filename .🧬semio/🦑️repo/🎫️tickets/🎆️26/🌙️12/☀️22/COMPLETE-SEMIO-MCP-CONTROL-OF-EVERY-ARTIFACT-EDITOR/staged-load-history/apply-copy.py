#!/usr/bin/env python3
"""📥️ Applies one staged step to the build copy instead of the live tree: apply-copy.py <step> [--check]"""
import pathlib, runpy, sys
module = runpy.run_path(str(pathlib.Path(__file__).with_name("apply.py")), run_name="apply")
main = module["main"]
main.__globals__["ROOT"] = module["ROOT"] / ".cache/native-mcp/src"
sys.exit(main(sys.argv[1:]))
