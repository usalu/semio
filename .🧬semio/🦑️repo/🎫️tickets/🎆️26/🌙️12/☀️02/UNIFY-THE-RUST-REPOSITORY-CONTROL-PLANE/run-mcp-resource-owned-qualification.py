"""📦 Check native resource projection, its public handler and scoped allocation change."""
from pathlib import Path
import subprocess
import sys
ticket=Path(__file__).resolve().parent
for label,cmd,args in [("mcp-resource-owned-laws","test",["--lib"]),("mcp-resource-owned-library","build",["--lib"])]:
    subprocess.run([sys.executable,ticket/"verify-native.py",label,cmd,"--locked","-p","semio-framework-repo-mcp",*args],check=True)
subprocess.run([sys.executable,ticket/"verify-mcp-owned-resource.py"],check=True)
