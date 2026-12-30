"""🏷️ Patch 59 as a bundle edit: a pick target without a label is ordered by its id and a fault of the pick list stays inside the list:
`fallback-pick-label.py <site>`; then `fallback-rename.py <published> <site>` and `fallback-seal.py <site>`."""
import glob, sys


def edit(path, pairs):
    text = open(path).read()
    for old, new in pairs:
        assert text.count(old) == 1, (old, text.count(old))
        text = text.replace(old, new)
    open(path, "w").write(text)


[shared] = [path for path in glob.glob(f"{sys.argv[1]}/assets/*.js") if "t.label.localeCompare(i.label)" in open(path).read()]
edit(shared, [("t.label.localeCompare(i.label)", "(t.label??t.id).localeCompare(i.label??i.id)")])
[shell] = glob.glob(f"{sys.argv[1]}/assets/*play-shell-*.js")
edit(shell, [("function cle({request:t,hoveredKey:e,onHoverKey:n,onPick:r,onDismiss:s,renderRow:o,title:a}){",
              'class cleGuard extends A.Component{state={failed:!1};static getDerivedStateFromError(){return{failed:!0}}componentDidCatch(t){console.error("[canvas-pick] the pick list failed",t),this.props.onDismiss()}render(){return this.state.failed?null:this.props.children}}'
              'function cle(t){return A.createElement(cleGuard,{key:t.request?.targets.map(DQ).join(" ")??"",onDismiss:t.onDismiss},A.createElement(cleList,t))}'
              "function cleList({request:t,hoveredKey:e,onHoverKey:n,onPick:r,onDismiss:s,renderRow:o,title:a}){")])
