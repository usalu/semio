"""💥️ Patch 47 as a bundle edit, for a site whose flow engine is not rebuilt: a stopped flow host names what stopped it:
`fallback-failure.py <site>`; then `fallback-seal.py <site>`."""
import glob, sys

[shell] = [path for path in glob.glob(f"{sys.argv[1]}/assets/*.js") if "n.pumping=!0" in open(path).read()]
text = open(shell).read()


def swap(old, new):
    global text
    assert text.count(old) == 1, (old, text.count(old))
    text = text.replace(old, new)


swap('n.closed=!0}finally{', 'n.closed=!0,n.failure=u,console.error("[flow] the Flow host stopped",u,u&&u.stack)}finally{')
swap('if(n.closed||n.closing)return q(new Error("Flow host is closed"));', 'if(n.closed||n.closing)return q(new Error("Flow host is closed",{cause:n.failure}));')
open(shell, "w").write(text)
